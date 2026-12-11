use cosmos_foundation::{CancellationToken, Error, ErrorCode, ErrorStage, Result};
use cosmos_index::{SortedIndices, U64KeySource, stable_sort};
use cosmos_pointset_checker::{CheckedPointSet, PointSetAdmission, PointSetCandidate};

const CHUNK: u64 = 256;
const SHIFT: i64 = 1_000_000_000;

fn construction_error(mut error: Error) -> Error {
    error.stage = Some(ErrorStage::CandidateConstruction);
    error
}

pub(crate) fn observe(cancel: CancellationToken<'_>) -> Result<()> {
    if cancel.is_cancelled() {
        return Err(construction_error(Error::new(ErrorCode::Cancelled)));
    }
    Ok(())
}

fn invariant() -> Error {
    construction_error(Error::new(ErrorCode::InternalInvariantViolation))
}

/// 两轴先加 SHIFT 后各占 32 位。x 位于高位，整键的 u64 序保持有符号坐标字典序。
fn key(x: i64, y: i64) -> Result<u64> {
    let shifted = |axis: i64| {
        axis.checked_add(SHIFT)
            .and_then(|value| u32::try_from(value).ok())
            .ok_or_else(invariant)
    };
    Ok((u64::from(shifted(x)?) << 32) | u64::from(shifted(y)?))
}

/// 排序键列和两列全排列只在此函数存活，退出后先退还排序费用再调用 Checker。
/// 构造时间 O(n log(n+1))，排序峰值为 3n 个 u64 与 k 个紧凑候选槽同时存活。
pub(crate) fn construct<'l, 'a>(
    admission: &'l PointSetAdmission<'a>,
) -> Result<CheckedPointSet<'l, 'a>> {
    let build = if admission.is_empty() {
        admission.candidate(0)?
    } else {
        sorted_candidate(admission).map_err(construction_error)?
    };
    build.verify()
}

fn sorted_candidate<'l, 'a>(
    admission: &'l PointSetAdmission<'a>,
) -> Result<PointSetCandidate<'l, 'a>> {
    let cancel = admission.cancellation();
    observe(cancel)?;
    let mut keys = admission.sort_buffer()?;
    {
        let mut writes = keys.loan();
        for index in 0..writes.capacity() {
            if index % CHUNK as usize == 0 {
                observe(cancel)?;
            }
            let (x, y) = admission.coordinates(index)?;
            writes.append(key(x, y)?)?;
        }
    }
    observe(cancel)?;
    let source = U64KeySource::<()>::new(keys.as_slice())?;
    let mut left = admission.sort_buffer()?;
    observe(cancel)?;
    let mut right = admission.sort_buffer()?;
    let mut left_loan = left.loan();
    let mut right_loan = right.loan();
    let sorted = stable_sort(&source, &mut left_loan, &mut right_loan, cancel)?;

    let mut count = 0u64;
    visit_distinct(&source, &sorted, cancel, |_| {
        count = count.checked_add(1).ok_or_else(invariant)?;
        Ok(())
    })?;
    let mut candidate = admission.candidate(count)?;
    visit_distinct(&source, &sorted, cancel, |ordinal| {
        let index = usize::try_from(ordinal).map_err(|_| invariant())?;
        let (x, y) = admission.coordinates(index)?;
        let x = i32::try_from(x).map_err(|_| invariant())?;
        let y = i32::try_from(y).map_err(|_| invariant())?;
        candidate.append(x, y)
    })?;
    Ok(candidate)
}

/// 只取每段等键首项。不从工作键反算最终坐标，而是按实际排序位置读取原始记录。
/// 扫描及最终复制每段最多 256 点，部分候选由拥有者完整回收。
fn visit_distinct(
    source: &U64KeySource<'_, ()>,
    sorted: &SortedIndices<'_, '_, '_, ()>,
    cancel: CancellationToken<'_>,
    mut visit: impl FnMut(u64) -> Result<()>,
) -> Result<()> {
    let mut previous = None;
    for rank in 0..sorted.len() {
        if rank % CHUNK == 0 {
            observe(cancel)?;
        }
        let position = sorted.source_at(rank)?;
        let value = source.read(position)?;
        if previous != Some(value) {
            visit(source.resolve(position)?)?;
            previous = Some(value);
        }
    }
    Ok(())
}
