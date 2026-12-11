use super::super::{Execution, MaterialBooleanOperation, PublishedRegion, input::Projection, invariant};
use crate::error::{capacity_error, observe, require};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{ArrangementFaces, ContourClosure, ContourInput, MaterialProgram, MaterialStep, try_sort};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
use cosmos_support_checker::{CheckedEventEmbedding, with_complete_contour_events, with_projected_fragments};
use core::{mem::size_of, ptr};

mod coverage;

#[derive(Clone, Copy)]
struct Occurrence<'a> {
    input: &'a PublishedRegion,
    allocation: usize,
    operation: MaterialBooleanOperation,
    position: usize,
}

pub(super) fn control_bytes() -> u64 {
    size_of::<(
        [BudgetedScratch<'_, Occurrence<'_>>; 4], [BudgetedScratch<'_, Projection<'_>>; 3],
        [BudgetedScratch<'_, MaterialStep>; 3], [BudgetedScratch<'_, usize>; 4],
        [BudgetedScratch<'_, ContourInput<'_, '_, '_>>; 2],
        [Occurrence<'_>; 6], [MaterialStep; 4], [&[Occurrence<'_>]; 4], [&[MaterialStep]; 3],
        [MaterialProgram<'_>; 5], [Option<&PublishedRegion>; 5], [CancellationToken<'_>; 7],
        [u64; 18], [usize; 18], [Result<()>; 6],
    )>() as u64 + coverage::control_bytes()
}

pub(super) fn directory_bytes(count: usize) -> Result<u64> {
    cosmos_memory::typed_scratch_allocation_bytes::<Occurrence<'_>>(count)
}

/// 整理目录前先覆盖所有并存源。Bridge 的 fixed 已包含完整驻留，在这里核实源并集。
/// 原生入口以无申请预扫描提供安全上界，必要时先计算真实并集。目录销毁后按
/// 核实的借用量建立执行账。
pub(super) fn measure<'a>(
    inputs: impl Iterator<Item = (MaterialBooleanOperation, &'a PublishedRegion)> + Clone, count: usize,
    input_bytes: u64, covered: Option<u64>, fixed: u64, limit: u64, cancel: CancellationToken<'_>,
) -> Result<u64> {
    observe(cancel)?;
    let funded = match covered {
        Some(_) => 0,
        None => {
            let directory = directory_bytes(count)?;
            let cap = coverage::available(limit, [input_bytes, fixed, directory])?;
            coverage::before_allocation(inputs.clone().map(|(_, input)| input), cap, cancel)?
        }
    };
    let borrowed = input_bytes.checked_add(funded).ok_or_else(capacity_error)?;
    let ledger = ResourceLedger::new(borrowed, fixed, limit, limit)?;
    let result = (|| {
        let rows = occurrences(inputs, count, &ledger, cancel)?;
        let actual = borrowed_bytes(rows.as_slice(), input_bytes, cancel)?;
        match covered {
            Some(bytes) => require(actual.checked_sub(input_bytes) == Some(bytes))?,
            None => require(actual <= borrowed)?,
        }
        Ok(actual)
    })();
    ledger.seal()?;
    result
}

fn occurrences<'l, 'a>(
    inputs: impl Iterator<Item = (MaterialBooleanOperation, &'a PublishedRegion)>,
    count: usize, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<BudgetedScratch<'l, Occurrence<'a>>> {
    observe(cancel)?;
    let mut rows = BudgetedScratch::try_allocate(ledger, count)?;
    for (position, (operation, input)) in inputs.enumerate() {
        observe(cancel)?;
        // 共享控制的地址唯一标识同一不可变载荷。仍用源对象地址区分实际逻辑角色。
        let [allocation, _] = coverage::source_key(input)?;
        rows.push(Occurrence { input, allocation, operation, position })?;
    }
    require(rows.as_slice().len() == count)?;
    try_sort(rows.as_mut_slice(), |left, right| {
        observe(cancel)?;
        let address = |row: &Occurrence<'_>| ptr::from_ref(row.input).addr();
        Ok((left.allocation, address(left), left.position).cmp(&(right.allocation, address(right), right.position)))
    })?;
    Ok(rows)
}

fn borrowed_bytes(rows: &[Occurrence<'_>], input_bytes: u64, cancel: CancellationToken<'_>) -> Result<u64> {
    let mut previous = None;
    let mut allocation = None;
    let mut borrowed = input_bytes;
    for row in rows {
        observe(cancel)?;
        if previous.is_some_and(|input| ptr::eq(input, row.input)) { continue; }
        let bytes = coverage::source_bytes(row.input, allocation == Some(row.allocation))?;
        borrowed = borrowed.checked_add(bytes).ok_or_else(capacity_error)?;
        previous = Some(row.input);
        allocation = Some(row.allocation);
    }
    Ok(borrowed)
}

impl Execution<'_, '_> {
    /// @brief 在同次账目内绑定实际有序输入、唯一发布对象和全部原闭游走。
    /// @post 同一对象只进入一次几何投影，指令和计数权重保留其全部出现。
    /// @complexity M 个出现、C 个原游走。地址整理 O(M log(M+1))，其余适配 O(M+C)，
    /// 数值投影按唯一对象的真正点、边、位长计量。
    pub(super) fn with_unique_program<'a, T>(
        &self,
        inputs: impl Iterator<Item = (MaterialBooleanOperation, &'a PublishedRegion)> + Clone,
        count: usize, operation: Option<MaterialBooleanOperation>, input_bytes: u64,
        consume: impl FnOnce(&ArrangementFaces<'_, '_, '_, '_, '_>,
            &CheckedEventEmbedding<'_, '_, '_, '_, '_, '_>, &[usize], usize, MaterialProgram<'_>) -> Result<T>,
    ) -> Result<T> {
        let cancel = self.cancel;
        let rows = occurrences(inputs.clone(), count, self.ledger, cancel)?;
        require(borrowed_bytes(rows.as_slice(), input_bytes, cancel)? == self.ledger.snapshot().borrowed)?;
        let mut projections = BudgetedScratch::try_allocate(self.ledger, count)?;
        let mut multiplicities = BudgetedScratch::try_allocate(self.ledger, count)?;
        let default = MaterialStep { operation: MaterialBooleanOperation::Union, role: usize::MAX };
        let mut steps = BudgetedScratch::try_allocate(self.ledger, count)?;
        for _ in 0..count {
            observe(cancel)?;
            steps.push(default)?;
        }
        let mut last = None;
        for row in rows.as_slice() {
            observe(cancel)?;
            if last.is_none_or(|input| !ptr::eq(input, row.input)) {
                projections.push(Projection { input: row.input })?;
                multiplicities.push(0usize)?;
                last = Some(row.input);
            }
            let role = projections.as_slice().len() - 1;
            multiplicities.as_mut_slice()[role] += 1;
            *steps.as_mut_slice().get_mut(row.position).ok_or_else(invariant)? = MaterialStep {
                operation: row.operation, role,
            };
        }
        drop(rows);
        // 逐原位置复查真实掩模身份、指令及实际重数。几何候选不能借用重排程序。
        let projections = projections.as_slice();
        let mut seen = self.slots::<usize>(projections.len())?;
        let mut verified = 0usize;
        for (position, (requested, input)) in inputs.enumerate() {
            observe(cancel)?;
            let step = steps.as_slice().get(position).ok_or_else(invariant)?;
            let projection = projections.get(step.role).ok_or_else(invariant)?;
            require(requested == step.operation && ptr::eq(input, projection.input))?;
            seen.as_mut_slice()[step.role] += 1;
            verified += 1;
        }
        require(verified == count && seen.as_slice().len() == multiplicities.as_slice().len())?;
        for (&actual, &expected) in seen.as_slice().iter().zip(multiplicities.as_slice()) {
            observe(cancel)?;
            require(actual == expected)?;
        }
        drop(seen);
        let program = match operation {
            Some(operation) => MaterialProgram::Count { operation, multiplicities: multiplicities.as_slice(), occurrences: count },
            None => MaterialProgram::Chain { steps: steps.as_slice() },
        };
        self.with_role_contours(projections, |contours, roles, found, bits| {
            with_complete_contour_events(contours, found, bits, self.ledger, cancel, |complete| {
                require(ptr::eq(contours, complete.events().original_contours()))?;
                self.arrange(complete, contours, |faces, embedding| {
                    consume(faces, embedding, roles, projections.len(), program)
                })
            })
        })
    }

    fn with_role_contours<T>(
        &self, projections: &[Projection<'_>],
        consume: impl FnOnce(&[ContourInput<'_, '_, '_>], &[usize], usize, [u64; 2]) -> Result<T>,
    ) -> Result<T> {
        let cancel = self.cancel;
        let walks = projections.iter().try_fold(0usize, |sum, projection| {
            observe(cancel)?;
            sum.checked_add(projection.input.walk_count()).ok_or_else(capacity_error)
        })?;
        with_projected_fragments(projections, self.ledger, cancel, |fragments, bits| {
            let mut contours = BudgetedScratch::try_allocate(self.ledger, walks)?;
            let mut roles = BudgetedScratch::try_allocate(self.ledger, walks)?;
            let mut tail = fragments;
            for (role, projection) in projections.iter().enumerate() {
                observe(cancel)?;
                let region = projection.input;
                for index in 0..region.walk_count() {
                    observe(cancel)?;
                    let len = region.walk(index).ok_or_else(invariant)?.edge_count();
                    let (edges, rest) = tail.split_at_checked(len).ok_or_else(invariant)?;
                    contours.push(ContourInput { fragments: edges, closure: ContourClosure::Closed })?;
                    roles.push(role)?;
                    tail = rest;
                }
            }
            require(tail.is_empty())?;
            let anchor = ContourInput { fragments: &fragments[..0], closure: ContourClosure::Closed };
            let original = if walks == 0 { &core::slice::from_ref(&anchor)[..0] } else { contours.as_slice() };
            consume(original, roles.as_slice(), fragments.len(), bits)
        })
    }
}
