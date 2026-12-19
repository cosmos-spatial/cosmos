use super::{
    arena::{Arena, Range, write_value}, check, evaluate::{Evaluator, Frame, value_bits}, narrow,
    frame::{LineProjectionFrame, Parameters}, result::{LineProjectionCost, Output, PublishedLineProjection},
    scalar::Numbers, source::{Source, span},
};
use super::super::{PublishedRegion, encode::Writer};
use crate::{
    error::{cancel_at, capacity_error, observe, observe_at, rejected, require},
    region_boolean::WORKING_SET_LIMIT,
};
use cosmos_foundation::{CancellationState, CancellationToken, Error, ErrorCode, ErrorStage, Result};
use cosmos_intersection::{FragmentInputLimbs, RationalInputLimbs, try_sort};
use cosmos_memory::{BufferLayout, Building, Frozen};
use cosmos_numeric::{FieldStorage, IntegerSign, NaturalCapacity, RationalRef};
use cosmos_runtime::{BudgetedBuffer, BudgetedScratch, PreparedResult, ResourceLedger, shared_result_control_cost};
use cosmos_support_checker::PublishedSupport;
use core::cmp::Ordering::{Equal, Greater};
use core::mem::size_of;

pub fn project_published_region(
    source: &PublishedRegion, frame: LineProjectionFrame<'_>, cancel: CancellationToken<'_>, outer: u64,
) -> Result<(PublishedLineProjection, LineProjectionCost)> {
    observe_at(cancel, ErrorStage::InputValidation)?;
    let exterior = source.component(0).ok_or_else(rejected)?;
    project(Source::Region(source, &exterior), frame, cancel, outer)
}

pub fn project_published_wire(
    source: &PublishedSupport, frame: LineProjectionFrame<'_>, cancel: CancellationToken<'_>, outer: u64,
) -> Result<(PublishedLineProjection, LineProjectionCost)> {
    project(Source::Wire(source), frame, cancel, outer)
}

pub(super) fn project(
    source: Source<'_>, frame: LineProjectionFrame<'_>, cancel: CancellationToken<'_>, outer: u64,
) -> Result<(PublishedLineProjection, LineProjectionCost)> {
    observe_at(cancel, ErrorStage::InputValidation)?;
    let borrowed = borrowed_bytes(source, frame, cancel)?;
    observe_at(cancel, ErrorStage::ResourceAdmission)?;
    let ledger = ResourceLedger::new(borrowed, control(outer)?, WORKING_SET_LIMIT, WORKING_SET_LIMIT)?;
    execute(source, frame, &ledger, cancel, |_| {}, |_| {}, || {})
}

pub(super) fn execute(
    source: Source<'_>, frame: LineProjectionFrame<'_>, ledger: &ResourceLedger, cancel: CancellationToken<'_>,
    before_order: impl FnOnce(&mut [Range]), before_freeze: impl FnOnce(&mut [u32]), before_commit: impl FnOnce(),
) -> Result<(PublishedLineProjection, LineProjectionCost)> {
    let result = prepare(source, frame, ledger, cancel, before_order, before_freeze).and_then(|(owner, count)| {
        let snapshot = ledger.snapshot();
        let cost = LineProjectionCost {
            borrowed_bytes: snapshot.borrowed,
            peak_controlled_bytes: snapshot.high_water,
            result_allocation_bytes: owner.allocation_bytes(),
            projected_edge_count: source.edge_count(),
        };
        before_commit();
        observe_at(cancel, ErrorStage::Commit)?;
        let words = owner.finish_for_return().map_err(|(error, _)| error)?;
        Ok((PublishedLineProjection { words, count }, cost))
    });
    if result.is_err() { ledger.seal()?; }
    result
}

fn prepare<'l>(
    source: Source<'_>, frame: LineProjectionFrame<'_>, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
    before_order: impl FnOnce(&mut [Range]), before_freeze: impl FnOnce(&mut [u32]),
) -> Result<(PreparedResult<'l, u32>, usize)> {
    let admission = cancel_at(ErrorStage::ResourceAdmission);
    let construction = cancel_at(ErrorStage::CandidateConstruction);
    let validation = cancel_at(ErrorStage::CandidateValidation);

    observe_at(cancel, ErrorStage::ResourceAdmission)?;
    let mut integer_words = [[0; 2]; 4];
    let inputs = frame_inputs(frame, &mut integer_words);
    let k = input_bits(source, inputs, cancel).map_err(admission)?;
    let bits = value_bits(k)?;
    let slots = NaturalCapacity::for_max_bits(bits)?.limb_capacity();
    let mut numbers = Numbers::new(bits, ledger, cancel).map_err(admission)?;
    observe_at(cancel, ErrorStage::InputValidation)?;
    let params = read_frame(inputs, &mut numbers)?;
    observe_at(cancel, ErrorStage::ResourceAdmission)?;
    let words = FieldStorage::<5>::words([slots; 5], slots)?;
    let mut frame_words = BudgetedScratch::try_allocate_filled(ledger, words, 0, cancel).map_err(admission)?;
    let frame_work = FieldStorage::from_buffer(frame_words.as_mut_slice(), [slots; 5], slots)?;
    let narrow = narrow::integer(inputs[2]).zip(narrow::integer(inputs[3])).map(|(x, y)| [x, y]);
    observe_at(cancel, ErrorStage::CandidateConstruction)?;
    let frame = Frame::new(&params, frame_work, narrow, cancel).map_err(construction)?;

    observe_at(cancel, ErrorStage::ResourceAdmission)?;
    let mut evaluator = Evaluator::new(slots, ledger, cancel).map_err(admission)?;
    let mut arena = Arena::new(ledger, source.count(), cancel).map_err(admission)?;
    observe_at(cancel, ErrorStage::ResourceAdmission)?;
    let mut candidate = BudgetedScratch::try_allocate(ledger, source.count())?;
    let mut indices = BudgetedScratch::try_allocate(ledger, source.count())?;
    observe_at(cancel, ErrorStage::CandidateConstruction)?;
    for i in 0..source.edge_count() {
        let input = source.edge(i, false, cancel).map_err(construction)?;
        evaluator.range(&input, &frame, &mut numbers, |range| {
            candidate.push(arena.push(range, cancel)?)
        }).map_err(construction)?;
        indices.push(i)?;
    }
    let points = source.points();
    for i in source.edge_count()..source.count() {
        observe_at(cancel, ErrorStage::CandidateConstruction)?;
        let mut words = [0; 2];
        let xy = points.read(i - source.edge_count(), &mut words)?;
        evaluator.point(xy, &frame, &mut numbers, |range| {
            candidate.push(arena.push(range, cancel)?)
        }).map_err(construction)?;
        indices.push(i)?;
    }
    before_order(candidate.as_mut_slice());
    observe_at(cancel, ErrorStage::CandidateConstruction)?;
    let ranges = candidate.as_slice();
    try_sort(indices.as_mut_slice(), |&a, &b| check::compare_indices([a, b], ranges, &arena, &mut numbers))
        .map_err(construction)?;
    let order = indices.as_slice();
    let merged = merge(order, ranges, &arena, &mut numbers, ledger).map_err(construction)?;
    let union = merged.as_slice();

    let count = union.len();
    let words = encode(None, inputs, union, &arena, &frame, &mut evaluator, &mut numbers).map_err(construction)?;
    observe_at(cancel, ErrorStage::CandidateConstruction)?;
    let mut owner = BudgetedBuffer::try_allocate(ledger, BufferLayout::for_capacity(words as u64)?)?;
    {
        let mut loan = owner.loan();
        loan.fill_to(words, 0, cancel).map_err(construction)?;
        let out = loan.as_mut_slice();
        require(encode(Some(out), inputs, union, &arena, &frame, &mut evaluator, &mut numbers).map_err(construction)? == words)?;
        before_freeze(out);
    }
    let frozen = owner.freeze(words).map_err(|(error, _)| error)?;
    let actual = Output { words: frozen.as_slice(), count };
    // 生产帧结束借用。独立核验从实际冻结帧重建平方范数，复用同一预算内的已初始化暂存。
    observe_at(cancel, ErrorStage::CandidateValidation)?;
    check::output(source, inputs, &actual, &arena, ranges, order, &mut evaluator, &mut numbers, slots, frame_words.as_mut_slice())
        .map_err(validation)?;
    drop(indices);
    drop(merged);
    drop(candidate);
    drop(arena);
    drop(evaluator);
    drop(frame_words);
    drop(numbers);
    observe_at(cancel, ErrorStage::Commit)?;
    let owner = frozen.try_prepare_shared().map_err(|(error, _)| error)?;
    Ok((owner, count))
}

/// 帧按值提供的 i64 在本次调用的四组临时字上展开。外部有理幅值只读借用。
pub(crate) fn frame_inputs<'a>(
    frame: LineProjectionFrame<'a>, words: &'a mut [[u32; 2]; 4],
) -> [RationalInputLimbs<'a>; 4] {
    match frame.0 {
        Parameters::Limbs(inputs) => inputs,
        Parameters::Integers(values) => {
            *words = values.map(|v| {
                let value = v.unsigned_abs();
                [value as u32, (value >> 32) as u32]
            });
            core::array::from_fn(|i| integer_input(values[i], &words[i]))
        }
    }
}

pub(super) fn read_frame<'a>(inputs: [RationalInputLimbs<'a>; 4], numbers: &mut Numbers<'_, '_>) -> Result<[RationalRef<'a, 'a>; 4]> {
    let invalid = || Error { code: ErrorCode::ContractMismatch, stage: Some(ErrorStage::InputValidation), input_index: None };
    let canceled = cancel_at(ErrorStage::InputValidation);
    let mut check = |input| numbers.rational(input).map_err(|e| match e.code {
        ErrorCode::CandidateRejected | ErrorCode::InternalInvariantViolation => invalid(),
        _ => canceled(e),
    });
    let [x, y, a, b] = inputs;
    let [x, y, a, b] = [check(x)?, check(y)?, check(a)?, check(b)?];
    if matches!([a.numerator().sign(), b.numerator().sign()], [IntegerSign::Zero, IntegerSign::Zero]) { return Err(invalid()); }
    Ok([x, y, a, b])
}

/// 为代数投影复用相同的有理幅值、既约性和非零方向合同。此处仅验证帧。
pub(crate) fn validate_frame(
    inputs: [RationalInputLimbs<'_>; 4], ledger: &ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<()> {
    let words = inputs.iter().map(|r| r.numerator.len().max(r.denominator.len())).max().unwrap_or(1);
    let bits = (words as u64).checked_mul(32).ok_or_else(capacity_error)?.max(1);
    let mut numbers = Numbers::new(bits, ledger, cancel).map_err(cancel_at(ErrorStage::InputValidation))?;
    read_frame(inputs, &mut numbers).map(|_| ())
}

fn integer_input(value: i64, words: &[u32; 2]) -> RationalInputLimbs<'_> {
    let size = (64 - value.unsigned_abs().leading_zeros()).div_ceil(32) as usize;
    let sign = match value.cmp(&0) {
        core::cmp::Ordering::Less => IntegerSign::Negative,
        Equal => IntegerSign::Zero,
        Greater => IntegerSign::Positive,
    };
    RationalInputLimbs { sign, numerator: &words[..size], denominator: &[1] }
}

fn input_bits(source: Source<'_>, inputs: [RationalInputLimbs<'_>; 4], cancel: CancellationToken<'_>) -> Result<u64> {
    let parameter_words = inputs.into_iter().map(|r| r.numerator.len().max(r.denominator.len())).max().unwrap_or(1);
    let mut k = (parameter_words as u64).checked_mul(32).ok_or_else(capacity_error)?.max(1);
    for i in 0..source.edge_count() {
        let input = source.edge(i, false, cancel)?;
        k = k.max(input.maximum_component_bits(cancel)?);
    }
    Ok(k.max(source.points().bits(cancel)?))
}

/// 原地排序后按闭区间的单调右端归并。相接闭区间继续延伸，未覆盖退化片保留。
fn merge<'l>(
    order: &[usize], ranges: &[Range], arena: &Arena<'_>, numbers: &mut Numbers<'_, '_>, ledger: &'l ResourceLedger,
) -> Result<BudgetedScratch<'l, Range>> {
    let mut out = BudgetedScratch::try_allocate(ledger, order.len())?;
    let mut current: Option<Range> = None;
    for &i in order {
        observe(numbers.cancel)?;
        let next = *ranges.get(i).ok_or_else(rejected)?;
        if let Some(Range([start, end])) = current {
            if arena.cmp(next.0[0], end, numbers)? != Greater {
                let right = if arena.cmp(next.0[1], end, numbers)? == Greater { next.0[1] } else { end };
                current = Some(Range([start, right]));
                continue;
            }
            out.push(Range([start, end]))?;
        }
        current = Some(next);
    }
    if let Some(last) = current { out.push(last)?; }
    Ok(out)
}

fn encode(
    output: Option<&mut [u32]>, frame_inputs: [RationalInputLimbs<'_>; 4], union: &[Range], arena: &Arena<'_>,
    frame: &Frame<'_, '_>, evaluator: &mut Evaluator<'_>, numbers: &mut Numbers<'_, '_>,
) -> Result<usize> {
    let count = union.len().checked_add(1).ok_or_else(capacity_error)?;
    let cancel = numbers.cancel;
    let mut writer = Writer::new(output, count, cancel);
    writer.begin_record()?;
    for value in frame_inputs { super::arena::write_rational(&mut writer, value)?; }
    for &Range([a, b]) in union {
        writer.begin_record()?;
        let values = [arena.get(a)?, arena.get(b)?];
        writer.word(usize::from(numbers.cmp(values[0], values[1])? == Equal))?;
        for value in values {
            let parameter = evaluator.endpoint(value, frame, numbers)?;
            write_value(&mut writer, parameter.input())?;
        }
    }
    let (actual, words) = writer.finish()?;
    require(actual == count)?;
    Ok(words)
}

pub(super) fn borrowed_bytes(
    source: Source<'_>, frame: LineProjectionFrame<'_>, cancel: CancellationToken<'_>,
) -> Result<u64> {
    let (borrowed, source_words) = source.borrow()?;
    let state = match source {
        Source::Parts(_) => cancel.borrowed_state_bytes(),
        _ => size_of::<CancellationState>(),
    };
    let borrowed = borrowed.checked_add(state as u64).ok_or_else(capacity_error)?;
    include_frame(borrowed, source_words, frame)
}

/// 将另一种自持投影的单一冻结载荷与重借的帧幅值合并计费。基础费用已含完整冻结分配。
pub(crate) fn include_image_frame(
    borrowed: u64, words: &[u32], frame: LineProjectionFrame<'_>,
) -> Result<u64> {
    include_frame(borrowed,[span(words)?,[0;2],[0;2]],frame)
}

pub(super) fn include_frame(
    borrowed: u64, source_words: [[usize; 2]; 3], frame: LineProjectionFrame<'_>,
) -> Result<u64> {
    let Parameters::Limbs(frame) = frame.0 else { return Ok(borrowed); };
    // 不同发布类型的载荷各自独立。帧的八个幅值片可相互重合或借自任一载荷。
    let mut spans = [[0usize; 2]; 11];
    spans[..3].copy_from_slice(&source_words);
    for (slot, words) in spans[3..].iter_mut().zip(frame.into_iter().flat_map(|r| [r.numerator, r.denominator])) {
        *slot = span(words)?;
    }
    spans.sort_unstable();
    let mut union = 0usize;
    let mut end = 0;
    for [a, b] in spans {
        union = union.checked_add(b.saturating_sub(a.max(end))).ok_or_else(capacity_error)?;
        end = end.max(b);
    }
    let extra = source_words.into_iter().try_fold(union, |n, [a, b]| {
        n.checked_sub(b.checked_sub(a).ok_or_else(capacity_error)?).ok_or_else(capacity_error)
    })?;
    borrowed.checked_add(extra as u64).ok_or_else(capacity_error)
}

pub(super) fn control(outer: u64) -> Result<u64> {
    let local = size_of::<(
        [ResourceLedger; 2], [Source<'_>; 8], [LineProjectionFrame<'_>; 5],
        [FragmentInputLimbs<'_>; 8], [RationalInputLimbs<'_>; 28], [RationalRef<'_, '_>; 80],
        [FieldStorage<'_, 24>; 5], [Evaluator<'_>; 4], [Frame<'_, '_>; 4],
        [super::equation::Equation<'_, '_>; 2], [Numbers<'_, '_>; 5],
        [Arena<'_>; 3], [Writer<'_, '_>; 6], [BudgetedScratch<'_, u32>; 15],
        [BudgetedBuffer<'_, u32, Building>; 4], [BudgetedBuffer<'_, u32, Frozen>; 4],
        [PreparedResult<'_, u32>; 4], [PublishedLineProjection; 4], [Output<'_>; 8],
        [Range; 16], [[usize; 2]; 20], [usize; 32], [CancellationToken<'_>; 24],
    )>() as u64;
    let numeric_leaf = cosmos_support_checker::contour_event_numeric_leaf_bytes().ok_or_else(capacity_error)?;
    [local, numeric_leaf, outer, shared_result_control_cost::<u32>()?]
        .into_iter().try_fold(0u64, |a, b| a.checked_add(b).ok_or_else(capacity_error))
}
