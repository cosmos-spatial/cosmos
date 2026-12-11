use super::{
    capacity::{layout, overflow},
    result::{FaceProbeEvidence, FaceProbeHit},
};
use crate::{overlap_preflight::invalid, storage::chunks};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_memory::BufferLayout;
use cosmos_numeric::{
    IntegerRef, IntegerSign, NaturalCapacity, NaturalRef, QuadraticBranch, RationalRef,
    integer_from_parts, natural_from_canonical_limbs,
};

#[cfg(test)]
mod tests;

/// 只存同一分量幅值行的说明。记录不携带跨调用借用；失败后的残留记录由下次构造覆盖。
#[derive(Default)]
pub struct FaceProbeSlot(Option<ProbeRecord>);

impl FaceProbeSlot {
    pub(super) fn capture(evidence: &FaceProbeEvidence<'_>) -> Self {
        let [x0, x1] = &evidence.x_bounds;
        let [y0, y1] = &evidence.y_bounds;
        let [x, y] = &evidence.start;
        let values = [x0, x1, y0, y1, x, y].map(RationalRecord::capture);
        let hit = evidence.hit.as_ref().map(|hit| HitRecord {
            arrival_half: hit.arrival_half,
            target_component: hit.target_component,
            target_cycle: hit.target_cycle,
            center: RationalRecord::capture(&hit.center),
            root: hit
                .root
                .as_ref()
                .map(|(branch, b)| (*branch, RationalRecord::capture(b))),
        });
        Self(Some(ProbeRecord {
            values,
            hit,
            refinement_bits: evidence.refinement_bits,
        }))
    }

    pub(super) fn target_cycle(&self) -> Result<Option<usize>> {
        Ok(self
            .0
            .as_ref()
            .ok_or_else(invalid)?
            .hit
            .as_ref()
            .map(|hit| hit.target_cycle))
    }

    /// 在原槽步长上观察实际有理分量位长。只检查表示和原许可，GCD 和几何交由完整读取与 Checker。
    pub(super) fn widths(
        &self,
        amplitudes: &[u32],
        capacity: &ProbeReadCapacity,
        cancel: CancellationToken<'_>,
    ) -> Result<[u64; 3]> {
        let record = self.0.as_ref().ok_or_else(invalid)?;
        let mut rows = amplitudes.chunks_exact(2 * capacity.value_words());
        let mut bits = |value: RationalRecord| {
            let (n, d) = value.parts(rows.next().ok_or_else(invalid)?, capacity, cancel)?;
            if d.limbs().is_empty() {
                return Err(Error::new(ErrorCode::CandidateRejected));
            }
            let bits = n.magnitude().bit_len().max(d.bit_len());
            if bits > capacity.value.max_bits() {
                return Err(invalid());
            }
            Ok(bits)
        };
        let [x0, x1, y0, y1, x, y] = record.values;
        let walls = bits(x0)?.max(bits(x1)?).max(bits(y0)?).max(bits(y1)?);
        let start_x = bits(x)?;
        let axis = walls.max(bits(y)?);
        let mut hit_x = 1;
        if let Some(hit) = &record.hit {
            hit_x = bits(hit.center)?;
            if let Some((_, root)) = hit.root {
                hit_x = hit_x.max(bits(root)?);
            }
        }
        Ok([axis, axis.max(start_x), hit_x])
    }

    pub(super) fn width_control_bytes() -> usize {
        core::mem::size_of::<(
            [&ProbeRecord; 1], [RationalRecord; 8], core::slice::ChunksExact<'_, u32>,
            [u64; 5], Result<u64>, Result<[u64; 3]>, Result<(IntegerRef<'_>, NaturalRef<'_>)>,
            [Option<&[u32]>; 2], Result<IntegerRef<'_>>, Result<NaturalRef<'_>>,
            &ProbeReadCapacity, [CancellationToken<'_>; 2],
        )>()
    }

    /// 以相同幅值行重建临时见证。有限个规范值依次共用同一套读取工作槽。
    pub(super) fn read<'o>(
        &self,
        amplitudes: &'o [u32],
        capacity: &ProbeReadCapacity,
        workspace: &mut [u32],
        cancel: CancellationToken<'_>,
    ) -> Result<FaceProbeEvidence<'o>> {
        let record = self.0.as_ref().ok_or_else(invalid)?;
        let mut values = amplitudes.chunks_exact(2 * capacity.value_words());
        let mut read = |value: RationalRecord| {
            value.read(
                values.next().ok_or_else(invalid)?,
                capacity,
                workspace,
                cancel,
            )
        };
        let [x0, x1, y0, y1, x, y] = record.values;
        let x_bounds = [read(x0)?, read(x1)?];
        let y_bounds = [read(y0)?, read(y1)?];
        let start = [read(x)?, read(y)?];
        let hit = match &record.hit {
            Some(hit) => {
                let center = read(hit.center)?;
                let root = match hit.root {
                    Some((branch, b)) => Some((branch, read(b)?)),
                    None => None,
                };
                Some(FaceProbeHit {
                    arrival_half: hit.arrival_half,
                    target_component: hit.target_component,
                    target_cycle: hit.target_cycle,
                    center,
                    root,
                })
            }
            None => None,
        };
        Ok(FaceProbeEvidence {
            x_bounds,
            y_bounds,
            start,
            hit,
            refinement_bits: record.refinement_bits,
        })
    }
}

struct ProbeRecord {
    values: [RationalRecord; 6],
    hit: Option<HitRecord>,
    refinement_bits: u64,
}

struct HitRecord {
    arrival_half: usize,
    target_component: usize,
    target_cycle: usize,
    center: RationalRecord,
    root: Option<(QuadraticBranch, RationalRecord)>,
}

#[derive(Clone, Copy)]
struct RationalRecord {
    sign: IntegerSign,
    numerator_words: usize,
    denominator_words: usize,
}

impl RationalRecord {
    fn capture(value: &RationalRef<'_, '_>) -> Self {
        Self {
            sign: value.numerator().sign(),
            numerator_words: value.numerator().magnitude().limbs().len(),
            denominator_words: value.denominator().limbs().len(),
        }
    }

    /// 只读取本行有效前缀，复用数值入口核对符号、规范幅值及最简有理资格。
    fn read<'o>(
        self,
        words: &'o [u32],
        capacity: &ProbeReadCapacity,
        workspace: &mut [u32],
        cancel: CancellationToken<'_>,
    ) -> Result<RationalRef<'o, 'o>> {
        let (numerator, denominator) = self.parts(words, capacity, cancel)?;
        RationalRef::check_reduced_parts(
            numerator,
            denominator,
            chunks::<4>(workspace, capacity.scratch.limb_capacity()),
            &capacity.value,
            &capacity.scratch,
            cancel,
        )
    }

    /// 按存储许可切开幅值槽，再按记录长度截取规范前缀。未使用的尾部不参与解释。
    fn parts<'o>(
        self,
        words: &'o [u32],
        capacity: &ProbeReadCapacity,
        cancel: CancellationToken<'_>,
    ) -> Result<(IntegerRef<'o>, NaturalRef<'o>)> {
        let (numerator, denominator) = words.split_at_checked(capacity.value_words()).ok_or_else(invalid)?;
        let numerator = natural_from_canonical_limbs(
            numerator.get(..self.numerator_words).ok_or_else(invalid)?,
            cancel,
        )?;
        let denominator = natural_from_canonical_limbs(
            denominator
                .get(..self.denominator_words)
                .ok_or_else(invalid)?,
            cancel,
        )?;
        let numerator = integer_from_parts(self.sign, numerator, cancel)?;
        Ok((numerator, denominator))
    }
}

pub(super) struct ProbeReadCapacity {
    value: NaturalCapacity,
    scratch: NaturalCapacity,
    pub(super) layout: BufferLayout<u32>,
}

impl ProbeReadCapacity {
    /// GCD 结果、两份操作数及余数共四槽，用 K+1 位的单槽许可覆盖各自需求。
    pub(super) fn new(value_bits: u64, has_probes: bool) -> Result<Self> {
        let value = NaturalCapacity::for_max_bits(value_bits)?;
        let scratch =
            NaturalCapacity::for_max_bits(value_bits.checked_add(1).ok_or_else(overflow)?)?;
        let words = if has_probes {
            scratch
                .limb_capacity()
                .checked_mul(4)
                .ok_or_else(overflow)?
        } else {
            0
        };
        Ok(Self {
            value,
            scratch,
            layout: layout(words)?,
        })
    }

    pub(super) fn value_words(&self) -> usize {
        self.value.limb_capacity()
    }

    pub(super) fn value_bits(&self) -> u64 { self.value.max_bits() }
}
