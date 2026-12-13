use cosmos_foundation::{CancellationToken, Result};
use cosmos_memory::SharedBuffer;
use cosmos_numeric::{IntegerSign, dyadic::{DyadicContext, DyadicInterval}};

use crate::error::{observe, rejected, require};
use super::{evaluate::Certificate, source::{Source, same_words}, unit::MeasureUnit};
use super::super::{encode::Writer, numbers::Record};

/// 精确读取一个非负闭区间。两端的分子是低字在前的规范 u32 幅值，空片表示零。
/// 各界等于其分子乘 2^-fraction_bits，宽度至多为 2^-requested_width_bits 个指定单位。
/// 所借数据属于测量结果本身，原几何和调用暂存释放后仍然有效。
#[derive(Clone, Copy, Debug)]
pub struct MeasureInterval<'a> {
    pub unit: MeasureUnit,
    pub requested_width_bits: u32,
    pub fraction_bits: u64,
    pub lower_numerator: &'a [u32],
    pub upper_numerator: &'a [u32],
}

/// 一次完整测量的实际受控账目及几何工作量。原几何构造与成功结果读取另计。
#[derive(Clone, Copy, Debug)]
pub struct MeasureCost {
    pub borrowed_bytes: u64,
    pub peak_controlled_bytes: u64,
    pub result_allocation_bytes: u64,
    /// 输入边、经过行或投影区间总数。投影计入零长单点。
    pub edge_count: usize,
    pub full_circle_walk_count: usize,
    pub refinement_rounds: u32,
}

/// 普通或代数区域自持的有证面积及全部边界长，包括孔边界。
pub struct PublishedRegionMeasure(pub(super) SharedBuffer<u32>);

impl PublishedRegionMeasure {
    /// 冻结的完整载荷与共享控制的实际费用。
    pub fn allocation_bytes(&self) -> u64 { self.0.allocation_bytes() }

    /// 平方纳米闭区间。O(1)，除借用外没有分配或幅值复制。
    pub fn area(&self) -> Result<MeasureInterval<'_>> {
        decode(self.0.as_slice())?.area.ok_or_else(rejected)
    }

    /// 纳米闭区间。O(1)，除借用外没有分配或幅值复制。
    pub fn boundary_length(&self) -> Result<MeasureInterval<'_>> {
        Ok(decode(self.0.as_slice())?.length)
    }
}

/// 自持的有证长度。线集、普通交接触曲段和代数余曲按几何支撑覆盖计一次。
/// 闭投影只计实际占用，保留间隙，单点为零。有向行程按选中的每次实际经过分别累加，反向重走也计正长。
pub struct PublishedWireLength(pub(super) SharedBuffer<u32>);

impl PublishedWireLength {
    /// 冻结的完整载荷与共享控制的实际费用。
    pub fn allocation_bytes(&self) -> u64 { self.0.allocation_bytes() }

    /// 纳米闭区间。O(1)，除借用外没有分配或幅值复制。
    pub fn length(&self) -> Result<MeasureInterval<'_>> {
        Ok(decode(self.0.as_slice())?.length)
    }
}

struct Decoded<'a> {
    area: Option<MeasureInterval<'a>>,
    length: MeasureInterval<'a>,
}

fn decode(words: &[u32]) -> Result<Decoded<'_>> {
    let mut row = Record::new(words);
    let shape = row.word()?;
    let requested = row.word()? as u32;
    let bits = row.word()? as u64 | (row.word()? as u64) << 32;
    let area = match shape {
        1 => None,
        2 => Some(read(&mut row, requested, bits, MeasureUnit::SquareNanometre, 2)?),
        _ => return Err(rejected()),
    };
    let length = read(&mut row, requested, bits, MeasureUnit::Nanometre, 1)?;
    row.finish()?;
    Ok(Decoded { area, length })
}

fn read<'a>(
    row: &mut Record<'a>, requested_width_bits: u32, fraction_bits: u64, unit: MeasureUnit, label: usize,
) -> Result<MeasureInterval<'a>> {
    require(row.word()? == label)?;
    let a = row.word()?;
    let b = row.word()?;
    let lower_numerator = row.take(a)?;
    let upper_numerator = row.take(b)?;
    Ok(MeasureInterval { unit, requested_width_bits, fraction_bits, lower_numerator, upper_numerator })
}

pub(super) fn encode(
    cert: &Certificate<'_, '_>, output: Option<&mut [u32]>, cancel: CancellationToken<'_>,
) -> Result<usize> {
    let mut writer = Writer::new(output, 0, cancel);
    writer.word(if cert.area.is_some() { 2 } else { 1 })?;
    writer.word(cert.requested as usize)?;
    writer.word((cert.fraction_bits as u32) as usize)?;
    writer.word((cert.fraction_bits >> 32) as usize)?;
    if let Some(area) = &cert.area { write(&mut writer, 2, area)?; }
    write(&mut writer, 1, &cert.length)?;
    Ok(writer.finish()?.1)
}

fn write(writer: &mut Writer<'_, '_>, label: usize, value: &DyadicInterval<'_>) -> Result<()> {
    let (ls, lower) = value.lower();
    let (us, upper) = value.upper();
    require(!matches!(ls, IntegerSign::Negative) && !matches!(us, IntegerSign::Negative))?;
    writer.word(label)?;
    writer.word(lower.len())?;
    writer.word(upper.len())?;
    writer.limbs(lower)?;
    writer.limbs(upper)
}

/// 在实际冻结字段上验证完整所有权绑定。真值包含性来源于同一冻结几何的有向构造。
/// 解码只验证封存的实际精度、单位和两界，复用可信算术，不接受外部候选角度。
pub(super) fn check(
    words: &[u32], source: Source<'_>, requested: u32, cert: &Certificate<'_, '_>,
    ctx: &DyadicContext<'_, '_>, cancel: CancellationToken<'_>,
) -> Result<()> {
    observe(cancel)?;
    let actual = decode(words)?;
    require(source.same(cert.source) && requested == cert.requested && source.is_region() == actual.area.is_some())?;
    match (actual.area, &cert.area) {
        (Some(a), Some(expected)) => check_interval(a, expected, MeasureUnit::SquareNanometre, requested, ctx, cancel)?,
        (None, None) => (),
        _ => return Err(rejected()),
    }
    check_interval(actual.length, &cert.length, MeasureUnit::Nanometre, requested, ctx, cancel)
}

fn check_interval(
    actual: MeasureInterval<'_>, expected: &DyadicInterval<'_>, unit: MeasureUnit, requested: u32,
    ctx: &DyadicContext<'_, '_>, cancel: CancellationToken<'_>,
) -> Result<()> {
    require(actual.unit == unit && actual.requested_width_bits == requested && actual.fraction_bits == ctx.fraction_bits())?;
    require(same_words(actual.lower_numerator, expected.lower().1, cancel)?
        && same_words(actual.upper_numerator, expected.upper().1, cancel)?)?;
    require(ctx.within_width(expected, u64::from(requested))?)
}
