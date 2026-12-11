use core::ptr::NonNull;
use core::sync::atomic::{Ordering, fence};
use cosmos_foundation::{Error, ErrorCode, Result};
use crate::BufferElement;
use super::{SharedControlLayout, count, release};
use super::inner::SharedInner;

/// 独立只读结果句柄；计数是唯一共享可变字段，无Weak/COW/裸指针出口。
/// 无Clone/Copy/Default；显式try_clone可失败。存活不依赖ledger/Workspace/
/// 创建调用/取消或Provider。safe forget只留存计数和块，不提前释放。
pub struct SharedBuffer<T: BufferElement> {
    pub(super) pointer: NonNull<SharedInner<T>>,
    pub(super) layout: SharedControlLayout<T>,
}

impl<T: BufferElement> SharedBuffer<T> {
    #[allow(unsafe_code)]
    fn inner(&self) -> &SharedInner<T> {
        // Safety：每个本值只由完整Unique移交或成功CAS增持形成；活跃handle
        // 数<=strong，故借用期间strong不可能到0。原控制/载荷块仍完整
        // 初始化且对齐，返回寿命绑定&self；载荷无写出口，strong全原子。
        unsafe { self.pointer.as_ref() }
    }

    /// 仅借用初始化前缀；O(1)，无申请，不能越过当前句柄寿命。
    pub fn as_slice(&self) -> &[T] { self.inner().payload.as_slice() }
    pub fn len(&self) -> usize { self.inner().payload.len() }
    pub fn is_empty(&self) -> bool { self.len() == 0 }
    pub fn capacity(&self) -> usize { self.inner().payload.capacity() }
    pub fn payload_allocation_bytes(&self) -> u64 { self.inner().payload.allocation_bytes() }
    pub fn control_allocation_bytes(&self) -> u64 { self.layout.allocation_bytes() }
    /// 完整载荷加控制字节；两个Layout上界与usize<=u64证明和可表示，O(1)。
    pub fn allocation_bytes(&self) -> u64 { self.inner().payload.allocation_bytes() + self.layout.allocation_bytes() }

    /// 完整载荷和共享控制的半开字节区间，用于当前只读同步调用计量地址并集。
    /// 地址只在当前借用期内有意义。值为整数，不能据此取得读写权限或稳定几何标识。
    /// 包含未初始化的载荷尾部和申请布局内的填充。O(1)，无申请。
    pub fn borrowed_allocation_ranges(&self) -> Result<[[usize; 2]; 2]> {
        let span = |start: usize, bytes: u64| {
            if bytes == 0 { return Ok([0, 0]); }
            let end = usize::try_from(bytes).ok().and_then(|size| start.checked_add(size))
                .ok_or_else(|| Error::new(ErrorCode::RepresentationCapacityExceeded))?;
            Ok([start, end])
        };
        Ok([
            span(self.as_slice().as_ptr().addr(), self.payload_allocation_bytes())?,
            span(self.pointer.addr().get(), self.control_allocation_bytes())?,
        ])
    }

    /// 活跃&self开始先检MAX_SHARED，再Relaxed CAS；超限本次不增持。
    /// 竞争失败使用观察值重试，成功后无失败形成唯一新handle。原句柄及
    /// 值保持；不申请、不abort。一次CAS为O(1)，竞争次数无固定上界；
    /// 已有持有及跨线程交接提供寿命/发布同步，不用Relaxed发布新载荷。
    pub fn try_clone(&self) -> Result<Self> {
        let mut current = self.inner().strong.load(Ordering::Relaxed);
        while !count::increment_step(&self.inner().strong, &mut current, count::MAX_SHARED)? {}
        Ok(Self { pointer: self.pointer, layout: self.layout })
    }
}

impl<T: BufferElement> Drop for SharedBuffer<T> {
    fn drop(&mut self) {
        if self.inner().strong.fetch_sub(1, Ordering::Release) != 1 { return; }
        // 每个合法handle恰减一次；只有一个线程能观察旧值1。Release连接
        // 各持有者最后访问，Acquire fence使这些访问先于载荷/控制析构。
        // 当前已无其他活跃handle或借用，forget仅增加差额，不会提前到0。
        fence(Ordering::Acquire);
        release::destroy(self.pointer, self.layout);
    }
}

// Safety：仅sealed且Send+Sync+'static的u8/u32/u64；Frozen载荷无写出口、
// 无线程绑定析构或外部借用。固定System可由另一线程按原参数归还。
// 唯一变动strong使用原子；合法handle及Release/Acquire保证最后释放
// 唯一且在全部访问之后，移动最终handle不会移动底层块或失效引用。
#[allow(unsafe_code)]
unsafe impl<T: BufferElement + Send + Sync + 'static> Send for SharedBuffer<T> {}

// Safety：共享&SharedBuffer仅产生共享载荷视图或原子CAS增持。T为sealed
// Send+Sync+'static，所有位数据保持Frozen；借用期间当前handle保活。
// 并发clone/drop不改变指针/Layout或载荷；最后释放前件同上述Send证明。
#[allow(unsafe_code)]
unsafe impl<T: BufferElement + Send + Sync + 'static> Sync for SharedBuffer<T> {}
