use cosmos_foundation::{Error, ErrorCode, ErrorStage, Result};
use cosmos_memory::Bitmap;

use crate::{
    PointSetAdmission,
    bounds::{CHUNK, bitmap_layout, count64, observe},
    point,
};

fn rejected() -> Error {
    Error::new(ErrorCode::CandidateRejected)
}

fn coordinates(word: u64) -> (i64, i64) {
    let (x, y) = point::unpack(word);
    (i64::from(x), i64::from(y))
}

/// m 为冻结载荷点数，n 为实际原始记录数。逐点按带符号坐标对查找命中，
/// 再检查私有位图的全部 m 个有效位。命中与覆盖分别证明无漏点和无多点，
/// 严格递增确定唯一结果。时间 O(n log(m+1) + n + m)，暂存 ceil(m/8) 字节。
/// 一段至多 256 个候选比较或原始记录查找。二分及位图段不借构造排序键。
pub(crate) fn verify(
    admission: &PointSetAdmission<'_>,
    words: &[u64],
    mut before_input_chunk: impl FnMut(usize),
) -> Result<()> {
    let cancel = admission.cancel;
    let stage = ErrorStage::CandidateValidation;
    observe(cancel, stage)?;
    let count = count64(words.len())?;
    if count > admission.len() {
        return Err(rejected());
    }
    let mut previous = None;
    for chunk in words.chunks(CHUNK) {
        observe(cancel, stage)?;
        for &word in chunk {
            let point = coordinates(word);
            if !point::in_range(point) || previous.is_some_and(|last| last >= point) {
                return Err(rejected());
            }
            previous = Some(point);
        }
    }

    observe(cancel, stage)?;
    let mut marks = admission.allocate(bitmap_layout(count)?, stage)?;
    let mut bitmap = Bitmap::prepare(marks.loan(), count)
        .map_err(|(error, _loan)| error)?
        .reset(cancel)
        .map_err(|(error, _dirty)| error)?;
    for index in 0..admission.source.len() {
        if index % CHUNK == 0 {
            before_input_chunk(index);
            observe(cancel, stage)?;
        }
        let original = admission.coordinates(index)?;
        let rank = words
            .binary_search_by(|&word| coordinates(word).cmp(&original))
            .map_err(|_| rejected())?;
        bitmap.mark(count64(rank)?)?;
    }
    if !bitmap.all_marked(cancel)? {
        return Err(rejected());
    }
    Ok(())
}
