use super::super::{
    PreparedRegion, PublishedRegionEdge, PublishedRegionGeometry::{self, Arc, Segment}, RegionPoint, RegionRational,
    encode::Writer, payload::Payload, separate::bounds::small_ratio,
};
use crate::error::{cancel_at, observe, rejected, require};
use cosmos_foundation::{CancellationToken, ErrorStage, Result};
use cosmos_memory::{BufferLayout, Building, Frozen};
use cosmos_numeric::IntegerSign;
use cosmos_runtime::{BudgetedBuffer, ResourceLedger};
use core::mem::size_of;

fn moved(value: RegionRational<'_>, shift: i128) -> Option<(i128, u64)> {
    let (num, den) = small_ratio(value)?;
    let translated = shift.checked_mul(i128::from(den))?.checked_add(num)?;
    u64::try_from(translated.unsigned_abs()).ok()?;
    Some((translated, den))
}

fn line_shift(a: RegionRational<'_>, b: RegionRational<'_>, [x, y]: [i128; 2]) -> Option<i128> {
    let (a, 1) = small_ratio(a)? else { return None; };
    let (b, 1) = small_ratio(b)? else { return None; };
    a.checked_mul(x)?.checked_add(b.checked_mul(y)?)
}

fn word_pair(magnitude: u64) -> [u32; 2] { [magnitude as u32, (magnitude >> 32) as u32] }

fn write_ratio(out: &mut Writer<'_, '_>, (num, den): (i128, u64)) -> Result<()> {
    let magnitude = u64::try_from(num.unsigned_abs()).map_err(|_| rejected())?;
    let sign = if num == 0 { IntegerSign::Zero } else if num < 0 { IntegerSign::Negative } else { IntegerSign::Positive };
    out.raw_rational(sign, &word_pair(magnitude)[..(64u32 - magnitude.leading_zeros()).div_ceil(32) as usize],
        &word_pair(den)[..(64u32 - den.leading_zeros()).div_ceil(32) as usize])
}

fn write_same(out: &mut Writer<'_, '_>, data: RegionRational<'_>) -> Result<()> {
    out.raw_rational(data.sign(), data.numerator_limbs(), data.denominator_limbs())
}

/// 整数平移保持点字典序、完整圆锚点与全部本地拓扑号。互素直线整系数的
/// 首两项不变，末项按与同法向记录相同的常数平移，因此有向边键仍然有序。
/// 快速算术限于可完整表示的幅值，退出资格时交一般变换路径。N 个记录、
/// L 个有效载荷字仅线性扫描并按实际长度写入，无动态索引或数值暂存。
fn write(
    input: &Payload<'_>, shift: [i128; 2], output: Option<&mut [u32]>, cancel: CancellationToken<'_>,
) -> Result<Option<usize>> {
    let shape = input.shape;
    let mut out = Writer::new(output, shape.records, cancel);
    for i in 0..shape.points {
        out.begin_record()?;
        for (axis, shift) in input.point(i)?.0.into_iter().zip(shift) {
            let Some(center) = moved(axis.center(), shift) else { return Ok(None); };
            let radical = axis.radical();
            out.word(match radical {
                None => 0, Some((cosmos_numeric::QuadraticBranch::Negative, _)) => 1,
                Some((cosmos_numeric::QuadraticBranch::Positive, _)) => 2,
            })?;
            write_ratio(&mut out, center)?;
            if let Some((_, value)) = radical { write_same(&mut out, value)?; }
        }
    }
    for i in 0..shape.edges {
        out.begin_record()?;
        let raw = input.raw_record(shape.points + i)?;
        out.limbs(raw.get(..7).ok_or_else(rejected)?)?;
        match input.edge(i)?.geometry {
            Segment { a, b, c } => {
                let Some(shift) = line_shift(a, b, shift).and_then(i128::checked_neg) else { return Ok(None); };
                let Some(c) = moved(c, shift) else { return Ok(None); };
                write_same(&mut out, a)?;
                write_same(&mut out, b)?;
                write_ratio(&mut out, c)?;
            }
            Arc { h, k, radius_squared, .. } => {
                let Some(h) = moved(h, shift[0]) else { return Ok(None); };
                let Some(k) = moved(k, shift[1]) else { return Ok(None); };
                write_ratio(&mut out, h)?;
                write_ratio(&mut out, k)?;
                write_same(&mut out, radius_squared)?;
            }
        }
    }
    for i in shape.points + shape.edges..shape.records {
        out.begin_record()?;
        out.limbs(input.raw_record(i)?)?;
    }
    let (records, words) = out.finish()?;
    require(records == shape.records)?;
    Ok(Some(words))
}

pub(super) fn measure(input: &Payload<'_>, shift: [i128; 2], cancel: CancellationToken<'_>) -> Result<Option<usize>> {
    write(input, shift, None, cancel)
}

pub(super) fn prepare<'l>(
    input: &Payload<'_>, shift: [i128; 2], words: usize, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
    before_freeze: impl FnOnce(&mut [u32]),
) -> Result<PreparedRegion<'l>> {
    let build = cancel_at(ErrorStage::CandidateConstruction);
    let mut owner = BudgetedBuffer::try_allocate(ledger, BufferLayout::for_capacity(words as u64)?)?;
    {
        let mut loan = owner.loan();
        loan.fill_to(words, 0, cancel).map_err(build)?;
        let output = loan.as_mut_slice();
        require(write(input, shift, Some(output), cancel).map_err(build)? == Some(words))?;
        before_freeze(output);
    }
    let frozen = owner.freeze(words).map_err(|(error, _)| error)?;
    let shape = input.shape;
    verify(input, &Payload { shape, words: frozen.as_slice() }, shift, cancel)
        .map_err(cancel_at(ErrorStage::CandidateValidation))?;
    let words = frozen.try_prepare_shared().map_err(|(error, _)| error)?;
    Ok(PreparedRegion { words, shape })
}

fn same(a: RegionRational<'_>, b: RegionRational<'_>, cancel: CancellationToken<'_>) -> Result<()> {
    require(core::mem::discriminant(&a.sign()) == core::mem::discriminant(&b.sign()))?;
    same_words(a.numerator_limbs(), b.numerator_limbs(), cancel)?;
    same_words(a.denominator_limbs(), b.denominator_limbs(), cancel)
}

fn same_words(a: &[u32], b: &[u32], cancel: CancellationToken<'_>) -> Result<()> {
    require(a.len() == b.len())?;
    for (a, b) in a.chunks(256).zip(b.chunks(256)) {
        observe(cancel)?;
        require(a == b)?;
    }
    Ok(())
}

/// 对实际冻结记录核对逆平移关系。相同规范点键顺序和几何全序由保序定理给出，
/// 原关联、解析弧方向、后继和成员必须以相同号逐项完整出现。
fn verify(input: &Payload<'_>, output: &Payload<'_>, shift: [i128; 2], cancel: CancellationToken<'_>) -> Result<()> {
    output.verify_directory()?;
    for i in 0..input.shape.points {
        observe(cancel)?;
        let [p, q] = [input.point(i)?, output.point(i)?];
        for ((p, q), t) in p.0.into_iter().zip(q.0).zip(shift) {
            inverse_center(p.center(), q.center(), t)?;
            match (p.radical(), q.radical()) {
                (None, None) => {}
                (Some((s, p)), Some((u, q))) if core::mem::discriminant(&s) == core::mem::discriminant(&u) => same(p, q, cancel)?,
                _ => return Err(rejected()),
            }
        }
    }
    let start = input.shape.points;
    for i in 0..input.shape.edges {
        observe(cancel)?;
        require(input.raw_record(start + i)?.get(..7) == output.raw_record(start + i)?.get(..7))?;
        match (input.edge(i)?.geometry, output.edge(i)?.geometry) {
            (Segment { a, b, c }, Segment { a: u, b: v, c: w }) => {
                same(a, u, cancel)?;
                same(b, v, cancel)?;
                let [x, y] = shift;
                let a = small_ratio(u).ok_or_else(rejected)?.0;
                let b = small_ratio(v).ok_or_else(rejected)?.0;
                let translation = a.checked_mul(x).and_then(|ax| b.checked_mul(y)?.checked_add(ax))
                    .and_then(i128::checked_neg).ok_or_else(rejected)?;
                inverse_center(c, w, translation)?;
            }
            (Arc { h, k, radius_squared, .. }, Arc { h: x, k: y, radius_squared: r, .. }) => {
                inverse_center(h, x, shift[0])?;
                inverse_center(k, y, shift[1])?;
                same(radius_squared, r, cancel)?;
            }
            _ => return Err(rejected()),
        }
    }
    for i in start + input.shape.edges..input.shape.records {
        observe(cancel)?;
        same_words(input.raw_record(i)?, output.raw_record(i)?, cancel)?;
    }
    Ok(())
}

fn inverse_center(p: RegionRational<'_>, q: RegionRational<'_>, shift: i128) -> Result<()> {
    let (p, d) = small_ratio(p).ok_or_else(rejected)?;
    let (num, den) = small_ratio(q).ok_or_else(rejected)?;
    let normalized = u64::try_from(num.unsigned_abs()).map_err(|_| rejected())?;
    require(den == d && num.checked_sub(shift.checked_mul(i128::from(den)).ok_or_else(rejected)?) == Some(p)
        && q.numerator_limbs().len() == (64u32 - normalized.leading_zeros()).div_ceil(32) as usize
        && q.denominator_limbs().len() == (64u32 - den.leading_zeros()).div_ceil(32) as usize
        && (num == 0) == matches!(q.sign(), IntegerSign::Zero))
}

pub(super) fn control() -> u64 {
    size_of::<(
        [Payload<'_>; 5], [Writer<'_, '_>; 3], [PublishedRegionEdge<'_>; 8], [RegionPoint<'_>; 8],
        [PublishedRegionGeometry<'_>; 8], [RegionRational<'_>; 16], [usize; 32], [i128; 32],
        [BudgetedBuffer<'_, u32, Building>; 3], [BudgetedBuffer<'_, u32, Frozen>; 3],
        [BufferLayout<u32>; 4], [CancellationToken<'_>; 8],
    )>() as u64
}
