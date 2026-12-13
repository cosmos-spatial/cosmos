//! 两路已经规范化的闭区间。以一份未输出的范围为上限，不展开端点表。
use super::{operation::Operation, super::{
    PublishedLineProjection as Projection, arena::{write_rational, write_value},
    scalar::{Numbers, Value},
}};
use crate::{error::{observe, rejected}, publication::encode::Writer};
use cosmos_foundation::Result;
use core::cmp::Ordering::{Greater, Less};

type Span<'a> = [Value<'a>; 2];

fn at(input: &Projection, i: usize) -> Result<Option<Span<'_>>> {
    if i == input.interval_count() { return Ok(None); }
    let item = input.interval(i).ok_or_else(rejected)?;
    Ok(Some([item.start.into(), item.end.into()]))
}

/// 按左端序取下一段。新起点大于目前上界时，之后的任何区间都不能再跨接这条空隙。
fn union(
    [a, b]: [&Projection; 2], writer: &mut Writer<'_, '_>, numbers: &mut Numbers<'_, '_>,
) -> Result<()> {
    let (mut i, mut j) = (0, 0);
    let mut current: Option<Span<'_>> = None;
    loop {
        observe(numbers.cancel)?;
        let (left, right) = (at(a, i)?, at(b, j)?);
        let take_left = match (left, right) {
            (None, None) => break,
            (Some(_), None) => true,
            (None, Some(_)) => false,
            (Some([x, _]), Some([y, _])) => numbers.cmp(x, y)? != Greater,
        };
        let next = if take_left {
            i += 1;
            left.ok_or_else(rejected)?
        } else {
            j += 1;
            right.ok_or_else(rejected)?
        };
        if let Some([start, end]) = current {
            if numbers.cmp(next[0], end)? != Greater {
                let high = if numbers.cmp(next[1], end)? == Greater { next[1] } else { end };
                current = Some([start, high]);
                continue;
            }
            emit([start, end], writer, numbers)?;
        }
        current = Some(next);
    }
    if let Some(last) = current { emit(last, writer, numbers)?; }
    Ok(())
}

/// 当前右端较小者在另一侧下一记录的左端之前结束。两端同位则两侧同时推进。
/// 同侧相邻记录之间严格分离，故先后两个非空交集也严格分离，无须再归并。
fn intersection(
    [a, b]: [&Projection; 2], writer: &mut Writer<'_, '_>, numbers: &mut Numbers<'_, '_>,
) -> Result<()> {
    let (mut i, mut j) = (0, 0);
    while let (Some([x, u]), Some([y, v])) = (at(a, i)?, at(b, j)?) {
        observe(numbers.cancel)?;
        let lo = if numbers.cmp(x, y)? == Less { y } else { x };
        let ends = numbers.cmp(u, v)?;
        let hi = if ends == Greater { v } else { u };
        if numbers.cmp(lo, hi)? != Greater { emit([lo, hi], writer, numbers)?; }
        i += usize::from(ends != Greater);
        j += usize::from(ends != Less);
    }
    Ok(())
}

pub(super) fn frame(input: &Projection, writer: &mut Writer<'_, '_>) -> Result<()> {
    writer.begin_record()?;
    let frame = input.frame()?;
    for r in frame.origin.into_iter().chain(frame.direction) { write_rational(writer, r.into())?; }
    Ok(())
}

pub(super) fn emit([a, b]: Span<'_>, writer: &mut Writer<'_, '_>, numbers: &mut Numbers<'_, '_>) -> Result<()> {
    writer.begin_record()?;
    writer.word(usize::from(numbers.cmp(a, b)?.is_eq()))?;
    write_value(writer, a)?;
    write_value(writer, b)
}

/// 第一次只计载荷字数和记录数，第二次按真实目录偏移写入。帧独占第 0 条。
pub(super) fn encode(
    inputs: [&Projection; 2], op: Operation, output: Option<&mut [u32]>, directory: usize,
    numbers: &mut Numbers<'_, '_>,
) -> Result<(usize, usize)> {
    let mut writer = Writer::new(output, directory, numbers.cancel);
    frame(inputs[0], &mut writer)?;
    match op {
        Operation::Union => union(inputs, &mut writer, numbers)?,
        Operation::Intersection => intersection(inputs, &mut writer, numbers)?,
    }
    writer.finish()
}
