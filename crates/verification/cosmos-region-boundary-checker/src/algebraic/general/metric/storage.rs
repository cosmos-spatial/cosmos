//! 发布固定拓扑顺序的精确表达式。两个索引引用同一自持载荷内的分子及正分母。
use super::{arena::{Arena, Binary, Id, Kind, read_parts, word}, scalar::Scalar};
use crate::error::{capacity_error, observe, rejected, require};
use cosmos_foundation::Result;
use cosmos_memory::SharedBuffer;
mod freeze;
pub(super) use freeze::prepare;

pub(super) const ROOTS: usize = 10;
const STRIDE: usize = 3;

/// 单个可读取的精确表达式节点。两子索引均指向当前标量所在结果内的前序节点。
#[derive(Clone, Copy)]
pub enum AlgebraicMetricExpression<'a> {
    Rational(super::super::view::AlgebraicRationalView<'a>),
    Add(u32, u32),
    Subtract(u32, u32),
    Multiply(u32, u32),
    Sqrt(u32),
}


pub(super) struct Layout<'a, const N: usize = ROOTS> {
    pub(super) ids: &'a [u32; N],
    nodes: &'a [u32],
    words: &'a [u32],
}

impl<'a, const N: usize> Layout<'a, N> {
    pub(super) fn read(words: &'a [u32]) -> Result<Self> {
        let (&count, words) = words.split_first().ok_or_else(rejected)?;
        let (ids, words) = words.split_first_chunk::<N>().ok_or_else(rejected)?;
        let count = (count as usize).checked_mul(STRIDE).ok_or_else(capacity_error)?;
        let (nodes, words) = words.split_at_checked(count).ok_or_else(rejected)?;
        require(ids.iter().all(|&id| (id as usize) < count / STRIDE))?;
        Ok(Self { ids, nodes, words })
    }

    fn kind(&self, id: Id) -> Result<Kind> {
        let index = (id as usize).checked_mul(STRIDE).ok_or_else(capacity_error)?;
        let &[tag, a, b] = self.nodes.get(index..).and_then(|w| w.first_chunk::<STRIDE>()).ok_or_else(rejected)?;
        let kind = match tag {
            0 => Kind::Rational { start: a, length: b },
            1 => Kind::Binary(Binary::Add, a, b),
            2 => Kind::Binary(Binary::Sub, a, b),
            3 => Kind::Binary(Binary::Mul, a, b),
            4 if b == 0 => Kind::Sqrt(a),
            _ => return Err(rejected()),
        };
        require(kind.children().into_iter().flatten().all(|child| child < id))?;
        Ok(kind)
    }

    pub(super) fn expression(&self, id: Id) -> Result<AlgebraicMetricExpression<'a>> {
        use AlgebraicMetricExpression::*;
        Ok(match self.kind(id)? {
            Kind::Rational { start, length } => Rational(super::super::view::AlgebraicRationalView(read_parts(self.words, start, length)?)),
            Kind::Binary(Binary::Add, a, b) => Add(a, b),
            Kind::Binary(Binary::Sub, a, b) => Subtract(a, b),
            Kind::Binary(Binary::Mul, a, b) => Multiply(a, b),
            Kind::Sqrt(r) => Sqrt(r),
        })
    }

    pub(super) fn import(&self, w: &mut Arena<'_, '_>, [n, d]: [Id; 2]) -> Result<Scalar> {
        let count = (n.max(d) as usize).checked_add(1).ok_or_else(capacity_error)?;
        require(count <= self.nodes.len() / STRIDE)?;
        let mut map = super::super::buffer::filled(w.ledger, count, None, w.cancel)?;
        let map = map.as_mut_slice();
        map[n as usize] = Some(0);
        map[d as usize] = Some(0);
        for i in (0..count).rev() {
            observe(w.cancel)?;
            if map[i].is_none() { continue; }
            for child in self.kind(word(i)?)?.children().into_iter().flatten() {
                map[child as usize] = Some(0);
            }
        }
        for i in 0..count {
            observe(w.cancel)?;
            if map[i].is_none() { continue; }
            let at = |id: Id| map[id as usize].ok_or_else(rejected);
            let id = match self.kind(word(i)?)? {
                Kind::Rational { start, length } => w.rational(read_parts(self.words, start, length)?)?,
                Kind::Binary(op, a, b) => w.binary(op, at(a)?, at(b)?)?,
                Kind::Sqrt(r) => w.sqrt(at(r)?)?,
            };
            map[i] = Some(id);
        }
        Ok(Scalar([map[n as usize].ok_or_else(rejected)?, map[d as usize].ok_or_else(rejected)?]))
    }
}

pub(super) fn layout(data: &SharedBuffer<u32>) -> Layout<'_> {
    Layout::read(data.as_slice()).expect("已核精确点对表达式载荷")
}
