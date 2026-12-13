use super::{
    arena::{Arena, Range}, edge_check, equation::Equation, evaluate::Evaluator, narrow, result::Output,
    scalar::{Numbers, identical, identical_value},
    source::Source,
};
use crate::error::{observe, rejected, require};
use cosmos_foundation::Result;
use cosmos_intersection::RationalInputLimbs;
use cosmos_numeric::FieldStorage;
use core::cmp::Ordering::{self, Equal, Greater, Less};

pub(super) fn compare_indices(
    indices: [usize; 2], ranges: &[Range], arena: &Arena<'_>, numbers: &mut Numbers<'_, '_>,
) -> Result<Ordering> {
    let [a, b] = indices.map(|i| ranges.get(i).map(|r| r.0[0]).ok_or_else(rejected));
    let order = arena.cmp(a?, b?, numbers)?;
    Ok(order.then_with(|| indices[0].cmp(&indices[1])))
}

/// @brief 独立核对同一冻结源及参数的真实投影。逐原边核实两端和弧内驻点，逐原点核实退化区间。
/// 用绑定原项的严格全序证明没有重复或遗漏，再逐份冻结区间检查连续覆盖及左右边界归属。
/// @pre 区间记录是本次冻结的实际可读载荷。原边目录、参数及中间精确字不可变。
/// @post 不合法的端点、缺失片段、桥接空隙或额外孤点均拒签。
/// @complexity 线性检查所选 E 条原边、P 个点和 U 个区间，算术随实际分量位长；额外数值槽 O(K) 位。
pub(super) fn output(
    source: Source<'_>, inputs: [RationalInputLimbs<'_>; 4], data: &Output<'_>,
    arena: &Arena<'_>, ranges: &[Range], order: &[usize], evaluator: &mut Evaluator<'_>, numbers: &mut Numbers<'_, '_>,
    slots: usize, equation_words: &mut [u32],
) -> Result<()> {
    let cancel = numbers.cancel;
    source.verify_binding()?;
    data.directory().verify()?;
    let actual = data.frame()?;
    let [ox, oy] = actual.origin;
    let [dx, dy] = actual.direction;
    let recorded = [ox, oy, dx, dy].map(Into::into);
    for (provided, recorded) in inputs.into_iter().zip(recorded) {
        require(identical(provided, recorded, cancel)?)?;
    }
    let [ox, oy, dx, dy] = recorded;
    let values = [numbers.rational(ox)?, numbers.rational(oy)?, numbers.rational(dx)?, numbers.rational(dy)?];
    let equation = Equation::new(values.each_ref(), [dx, dy],
        FieldStorage::from_buffer(equation_words, [slots; 3], slots)?, cancel)?;
    require(ranges.len() == source.count() && order.len() == ranges.len())?;
    for (id, range) in ranges.iter().enumerate() {
        observe(cancel)?;
        let [a, b] = range.0;
        let values = [arena.get(a)?, arena.get(b)?];
        let (w, work) = evaluator.workspace();
        if id < source.edge_count() {
            let edge = source.edge(id, true, cancel)?;
            edge_check::verify(&edge, values, &equation, w, work, numbers)?;
        } else {
            let points = source.points();
            let mut words = [0; 2];
            let xy = points.read(id - source.edge_count(), &mut words)?;
            edge_check::verify_point(xy, values, &equation, w, work, numbers)?;
        }
        for (key, proved) in range.0.into_iter().zip(values) {
            require(key.bounds == narrow::cached_bounds(proved))?;
        }
    }
    for pair in order.windows(2) {
        observe(cancel)?;
        // 原项序号平局规则保证全排列。读取实际幅值认证次序，不借生产排序包络。
        let left = ranges.get(pair[0]).ok_or_else(rejected)?;
        let right = ranges.get(pair[1]).ok_or_else(rejected)?;
        let order = numbers.cmp(arena.get(left.0[0])?, arena.get(right.0[0])?)?;
        require(order.then_with(|| pair[0].cmp(&pair[1])) == Less)?;
    }

    let mut remaining = order;
    let mut previous = None;
    for i in 0..data.count {
        observe(cancel)?;
        let actual = data.interval(i)?;
        let first = ranges.get(*remaining.first().ok_or_else(rejected)?).ok_or_else(rejected)?;
        let left = arena.get(first.0[0])?;
        if let Some(end) = previous { require(numbers.cmp(end, left)? == Less)?; }
        {
            let transformed = equation.value(actual.start.into(), evaluator.field_storage()?, numbers)?;
            require(identical_value(left, transformed.input(), cancel)?)?;
        }
        let right = equation.value(actual.end.into(), evaluator.field_storage()?, numbers)?;
        let right = right.input();
        let end_order = numbers.cmp(left, right)?;
        require(end_order != Greater && actual.is_point == (end_order == Equal))?;

        // 由冻结右端点划分候选。每条归入的真实区间起点不得超出已证覆盖，
        // 终点不得越过冻结右端。只有实际到达右端才能结束本段。
        let mut reached = left;
        while let Some((&id, rest)) = remaining.split_first() {
            let range = ranges.get(id).ok_or_else(rejected)?;
            let lo = arena.get(range.0[0])?;
            if numbers.cmp(lo, right)? == Greater { break; }
            let hi = arena.get(range.0[1])?;
            require(numbers.cmp(left, lo)? != Greater && numbers.cmp(lo, reached)? != Greater
                && numbers.cmp(hi, right)? != Greater)?;
            if numbers.cmp(hi, reached)? == Greater { reached = hi; }
            remaining = rest;
        }
        require(identical_value(reached, right, cancel)?)?;
        previous = Some(reached);
    }
    require(remaining.is_empty())
}
