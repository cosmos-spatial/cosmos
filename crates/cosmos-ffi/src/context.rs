mod trace_kind;
pub(crate) use trace_kind::TraceKind;

use crate::{
    abi::Handle,
    allocations::{Allocations, CoveredAllocations, Ownership, Registration},
    cancellation::{CancelAllocation, CancelOwner},
    object::{Object, geometry_storage},
    status::{ALLOCATION, BUDGET, CANCELLED, HANDLE, INTERNAL, LIMIT, Result},
};
use cosmos_api::{CancellationState, CancellationToken};
use std::{
    mem::size_of,
    ptr::NonNull,
    sync::atomic::{AtomicU32, Ordering},
};

#[cfg(test)]
mod tests;

pub(crate) const MAX_OBJECTS: usize = 4096;
pub(crate) const WORKING_LIMIT: u64 = 16 * 1024 * 1024 * 1024;
const SLOT_BITS: u32 = 12;
const GENERATION_MAX: u32 = (1 << (32 - SLOT_BITS)) - 1;
static LAST_ID: AtomicU32 = AtomicU32::new(0);

struct Slot {
    object: Option<Object>,
    bytes: u64,
    ownership: Ownership,
    generation: u32,
    next: Option<u16>,
}

/// 一次申请、固定容量的对象目录。空闲槽只由链首分配，耗尽代际的槽退出链。
/// 同一存活上下文由调用者独占。槽操作 O(1)。共享申请经固定桶目录登记，
/// 常用路径每块期望 O(1)，极端散列冲突下受目录容量上界约束。
pub(crate) struct Context {
    slots: Vec<Slot>,
    allocations: Allocations,
    free: Option<u16>,
    id: u32,
    live_bytes: u64,
    cancellation: Option<CancelOwner>,
    pub(crate) poisoned: bool,
}

impl Context {
    pub(crate) fn new(control: u64) -> Result<Self> {
        let count = MAX_OBJECTS;
        bounded(
            control,
            size_of::<Self>() as u64 + (count * size_of::<Slot>()) as u64,
        )?;
        let mut slots = Vec::new();
        slots.try_reserve_exact(count).map_err(|_| ALLOCATION)?;
        let reserved = bounded(
            control,
            size_of::<Self>() as u64 + (slots.capacity() * size_of::<Slot>()) as u64,
        )?;
        let allocations = Allocations::new(reserved)?;
        for index in 0..count {
            let next = (index + 1 < count).then_some((index + 1) as u16);
            slots.push(Slot {
                object: None,
                bytes: 0,
                ownership: Ownership::default(),
                generation: 1,
                next,
            });
        }
        // 到达最大值后拒绝新上下文。原子操作只分配身份，无全局对象表。
        let previous = LAST_ID
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |id| id.checked_add(1))
            .map_err(|_| LIMIT)?;
        Ok(Self {
            slots,
            allocations,
            free: Some(0),
            id: previous + 1,
            live_bytes: 0,
            cancellation: None,
            poisoned: false,
        })
    }

    pub(crate) fn has_room(&self) -> Result<()> {
        self.free.ok_or(LIMIT).map(|_| ())
    }

    pub(crate) fn outer(&self, covered: u64, extra: u64) -> Result<u64> {
        let resident = size_of::<Self>() as u64
            + (self.slots.capacity() * size_of::<Slot>()) as u64
            + self.allocations.allocation_bytes()
            + self.live_bytes
            + self.cancellation.as_ref().map_or(0, |_| CancelOwner::BYTES);
        bounded(resident.checked_sub(covered).ok_or(INTERNAL)?, extra)
    }

    pub(crate) fn publish_work(&mut self, object: Object, control: u64) -> Result<Handle> {
        let index = self.free.ok_or(LIMIT)?;
        let storage = object.storage()?;
        let registration = self.allocations.plan(storage.ranges)?;
        let charge = bounded(storage.exclusive, registration.new_bytes)?;
        bounded(self.outer(0, control)?, charge)?;
        self.check_cancel()?;
        self.live_bytes += charge;
        Ok(self.store(index, object, storage.exclusive, registration))
    }

    pub(crate) fn cancel_state(&self) -> Option<&CancellationState> {
        self.cancellation.as_ref().map(CancelOwner::state)
    }

    pub(crate) fn cancel(&self) -> CancellationToken<'_> {
        self.cancel_state().map_or(CancellationToken::empty(), CancellationState::token)
    }

    pub(crate) fn check_cancel(&self) -> Result<()> {
        if self.cancel().is_cancelled() { Err(CANCELLED) } else { Ok(()) }
    }

    #[cfg(test)]
    pub(crate) fn leave_test_budget(&mut self, available: u64) {
        self.live_bytes += WORKING_LIMIT - self.outer(0, available).unwrap();
    }

    /// Safety：若有新源，其 C 引用在本次调用期间保持存活。
    pub(crate) unsafe fn set_cancel(&mut self, source: Option<NonNull<CancelAllocation>>, control: u64) -> Result<()> {
        let Some(source) = source else {
            self.cancellation = None;
            return Ok(());
        };
        if self.cancellation.as_ref().is_some_and(|owner| owner.matches(source)) {
            return Ok(());
        }
        // 新旧源的持有期短暂重叠，先准入实占，再尝试获取引用。
        self.outer(0, bounded(control, CancelOwner::BYTES)?)?;
        // Safety：C 调用方为取得新引用提供有效的共享源。
        self.cancellation = Some(unsafe { CancelOwner::retain(source)? });
        Ok(())
    }

    fn store(&mut self, index: u16, object: Object, bytes: u64, registration: Registration) -> Handle {
        let ownership = self.allocations.retain(registration);
        let slot = &mut self.slots[usize::from(index)];
        let serial = (slot.generation << SLOT_BITS) | u32::from(index);
        self.free = slot.next.take();
        slot.bytes = bytes;
        slot.ownership = ownership;
        slot.object = Some(object);
        (u64::from(self.id) << 32) | u64::from(serial)
    }

    /// 原容器的所有物理申请均随子句柄移交。预检三个目标槽及任意可败计量后，
    /// 先新建登记引用，再摘除父登记，不间断已有费用或幅值的所有权。
    pub(crate) fn take_parts(&mut self, handle: Handle, control: u64) -> Result<[Handle; 3]> {
        let parent = self.index(handle)?;
        let slot = &self.slots[parent];
        let Some(Object::Parts(value)) = &slot.object else { return Err(HANDLE); };
        if slot.bytes != 0 { return Err(INTERNAL); }
        self.outer(0, control)?;
        let mut plans = [None, None, None];
        let mut free = self.free;
        for (plan, source) in plans.iter_mut().zip(value.sources()) {
            let Some(source) = source else { continue; };
            let target = free.ok_or(LIMIT)?;
            free = self.slots[usize::from(target)].next;
            let storage = geometry_storage(source)?;
            let registration = self.allocations.plan(storage.ranges)?;
            if registration.new_bytes != 0 || storage.exclusive != 0 { return Err(INTERNAL); }
            *plan = Some((target, registration));
        }
        let Some(Object::Parts(value)) = self.slots[parent].object.take() else { unreachable!() };
        let mut handles = [0; 3];
        for ((out, plan), object) in handles.iter_mut().zip(plans).zip(value.into_objects()) {
            match (plan, object) {
                (Some((target, registration)), Some(object)) => {
                    *out = self.store(target, object, 0, registration);
                }
                (None, None) => (),
                _ => unreachable!("同类分维视图与所有权一致"),
            }
        }
        self.retire(parent);
        Ok(handles)
    }

    /// 按入口限定边界报告的类型，消耗一份报告，只移动既有代数区域。
    /// 需要一个空闲槽，失败时报告仍然可读。与 take_parts 一样，移交不受取消影响。
    /// 按固定数量的物理范围查表，复杂度另计现有登记桶的探测。
    pub(crate) fn take_traced_region(&mut self, handle: Handle, control: u64, kind: TraceKind) -> Result<Handle> {
        self.outer(0, control)?;
        let parent = self.index(handle)?;
        let slot = &self.slots[parent];
        let report = slot.object.as_ref().ok_or(HANDLE)?;
        if !kind.accepts(report) { return Err(HANDLE); }
        if slot.bytes != 0 { return Err(INTERNAL); }
        let target = self.free.ok_or(LIMIT)?;
        let area = match report {
            Object::CoverageTrace(t) => cosmos_api::bridge::coverage_region_ranges(t),
            Object::MixedChainTrace(t) => cosmos_api::bridge::mixed_chain_region_ranges(t),
            Object::RoundTrace(t) => cosmos_api::bridge::round_trace_region_ranges(t),
            Object::RoundBooleanTrace(t) => cosmos_api::bridge::round_boolean_region_ranges(t),
            _ => unreachable!(),
        }.map_err(crate::status::kernel)?;
        let mut ranges = [[0; 2]; crate::allocations::RANGES];
        ranges[..area.len()].copy_from_slice(&area);
        let registration = self.allocations.plan(ranges)?;
        if registration.new_bytes != 0 { return Err(INTERNAL); }

        // 到这里全部可失败检查已经结束。移动区域，实际销毁目录与切点，先保留
        // 区域的物理登记，再撤销原登记，确保共享的区域从未被退账。
        let area = match self.slots[parent].object.take() {
            Some(Object::CoverageTrace(t)) => t.into_region(),
            Some(Object::MixedChainTrace(t)) => t.into_region(),
            Some(Object::RoundTrace(t)) => t.into_region(),
            Some(Object::RoundBooleanTrace(t)) => t.into_region(),
            _ => unreachable!(),
        };
        let result = self.store(target, Object::AlgebraicRegion(area), 0, registration);
        self.retire(parent);
        Ok(result)
    }

    /// 只交出同次签发的普通交。预检单槽及全部登记后再摘取，失败时保留原报告。
    /// 固定数量的几何范围按现有登记桶定位，预取消不影响所有权移交。
    pub(crate) fn take_round_intersection(&mut self, handle: Handle, control: u64) -> Result<Handle> {
        self.outer(0, control)?;
        let parent = self.index(handle)?;
        let slot = &self.slots[parent];
        let Some(Object::RoundIntersectionTrace(trace)) = &slot.object else { return Err(HANDLE); };
        let target = self.free.ok_or(LIMIT)?;
        let (ranges, directory) = cosmos_api::bridge::round_contact_storage(trace).map_err(crate::status::kernel)?;
        if slot.bytes != directory { return Err(INTERNAL); }
        let registration = self.allocations.plan(ranges)?;
        if registration.new_bytes != 0 { return Err(INTERNAL); }

        // into_intersection 销毁独占原号目录，普通交的物理范围无变化。
        // 保留新登记后再退父槽，至此才减去目录实占。
        let Some(Object::RoundIntersectionTrace(trace)) = self.slots[parent].object.take() else { unreachable!() };
        let parts = crate::parts::Parts::AlgebraicIntersection(trace.into_intersection());
        let result = self.store(target, Object::Parts(parts), 0, registration);
        self.retire(parent);
        Ok(result)
    }

    pub(crate) fn get(&self, handle: Handle) -> Result<&Object> {
        self.slots[self.index(handle)?]
            .object
            .as_ref()
            .ok_or(HANDLE)
    }

    /// 批量准备保留完整驻留，覆盖量仅供内核复核后向执行账移交。覆盖量包括每个
    /// 不同区域槽的内联值及物理载荷并集。只有混合入口接受代数区域，
/// 不同外扩和原料可指向同一登记申请，必须按登记号再去重。
    /// 以槽号和登记号分别去重，O(M) 时间及固定容量位表，M 为实际操作数出现次数。
    pub(crate) fn region_batch_outer<const MIXED: bool>(&self, handles: impl Iterator<Item = Handle>, live: u64) -> Result<(u64, u64)> {
        const SLOT_WORDS: usize = MAX_OBJECTS.div_ceil(64);
        let control = size_of::<([u64; SLOT_WORDS], CoveredAllocations, [usize; 12])>() as u64;
        self.outer(0, bounded(live, control)?)?;
        let mut slots = [0u64; SLOT_WORDS];
        let mut allocations = CoveredAllocations::new();
        let mut bytes = 0;
        for handle in handles {
            self.check_cancel()?;
            let index = self.index(handle)?;
            let slot = &self.slots[index];
            let object = match &slot.object {
                Some(item @ Object::Region(_)) => item,
                Some(item @ Object::AlgebraicRegion(_)) if MIXED => item,
                _ => return Err(HANDLE),
            };
            let mask = 1 << (index % 64);
            let word = &mut slots[index / 64];
            if *word & mask == 0 {
                *word |= mask;
                bytes = bounded(bytes, object.borrowed_inline())?;
                bytes = bounded(bytes, self.allocations.cover(slot.ownership, &mut allocations)?)?;
            }
        }
        Ok((self.outer(0, live)?, bytes))
    }

    pub(crate) fn release(&mut self, handle: Handle) -> Result<()> {
        let index = self.index(handle)?;
        let slot = &mut self.slots[index];
        let object = slot.object.take().ok_or(HANDLE)?;
        drop(object);
        self.retire(index);
        Ok(())
    }

    fn retire(&mut self, index: usize) {
        let slot = &mut self.slots[index];
        self.live_bytes -= slot.bytes + self.allocations.release(slot.ownership);
        slot.bytes = 0;
        slot.ownership = Ownership::default();
        if slot.generation < GENERATION_MAX {
            slot.generation += 1;
            slot.next = self.free.replace(index as u16);
        }
    }

    fn index(&self, handle: Handle) -> Result<usize> {
        if handle >> 32 != u64::from(self.id) {
            return Err(HANDLE);
        }
        let serial = handle as u32;
        let index = (serial & (MAX_OBJECTS as u32 - 1)) as usize;
        self.slots
            .get(index)
            .filter(|slot| slot.generation == serial >> SLOT_BITS)
            .map(|_| index)
            .ok_or(HANDLE)
    }
}

pub(crate) fn bounded(base: u64, extra: u64) -> Result<u64> {
    base.checked_add(extra)
        .filter(|&total| total <= WORKING_LIMIT)
        .ok_or(BUDGET)
}
