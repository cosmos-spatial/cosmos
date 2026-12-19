//! 冻结载荷按帧、端点的次序保存。局部表达式及幅值只借自单一结果。
use super::{AlgebraicProjectedScalar, super::arena::{read_parts,word}};
use crate::{algebraic::general::view::AlgebraicRationalView, LineProjectionFrame, error::{capacity_error,rejected,require}};
use cosmos_foundation::Result;
use cosmos_memory::SharedBuffer;

/// 以纳米表示的锚 O 和非零方向 d，参数 t 对应 O+t d。
#[derive(Clone,Copy)]
pub struct AlgebraicProjectionFrameView<'a> {
    pub origin: [AlgebraicRationalView<'a>; 2],
    pub direction: [AlgebraicRationalView<'a>; 2],
}

impl<'a> AlgebraicProjectionFrameView<'a> {
    pub(super) fn inputs(self) -> [cosmos_intersection::RationalInputLimbs<'a>;4] {
        let [ox,oy] = self.origin;
        let [dx,dy] = self.direction;
        [ox.0,oy.0,dx.0,dy.0]
    }

    /// 借用本次冻结帧再次投影。四个有理分量无需转换。
    pub fn as_frame(self) -> LineProjectionFrame<'a> {
        LineProjectionFrame::from_limbs(self.origin.map(|x| x.0), self.direction.map(|x| x.0))
    }
}

/// 按参数递增排列的一个非空闭区间。
pub struct AlgebraicProjectedInterval<'a> {
    pub start: AlgebraicProjectedScalar<'a>,
    pub end: AlgebraicProjectedScalar<'a>,
    pub is_point: bool,
}

/// 相邻两个占用区间之间的极大开区间。端点本身属于占用。
pub struct AlgebraicProjectionGap<'a> {
    pub start: AlgebraicProjectedScalar<'a>,
    pub end: AlgebraicProjectedScalar<'a>,
}

/// 已验证的一维精确参数集。按真值严格分离，结果自持，端点不限制为二次根式。
pub struct PublishedAlgebraicProjection(pub(super) SharedBuffer<u32>);

impl PublishedAlgebraicProjection {
    pub fn allocation_bytes(&self) -> u64 { self.0.allocation_bytes() }
    pub fn interval_count(&self) -> usize { self.0.as_slice()[0] as usize }
    pub fn is_empty(&self) -> bool { self.interval_count() == 0 }
    pub fn gap_count(&self) -> usize { self.interval_count().saturating_sub(1) }

    /// O(1) 借用完整有理帧，包括空投影。
    pub fn frame(&self) -> Result<AlgebraicProjectionFrameView<'_>> {
        Directory::read(self.0.as_slice())?.frame()
    }

    /// O(1) 借用第 i 个闭区间。越界返回 None。
    pub fn interval(&self, i: usize) -> Option<AlgebraicProjectedInterval<'_>> {
        let dir = Directory::read(self.0.as_slice()).ok()?;
        let [a,b] = dir.interval(i).ok()?;
        Some(AlgebraicProjectedInterval {
            start: AlgebraicProjectedScalar { owner:self, data:a },
            end: AlgebraicProjectedScalar { owner:self, data:b },
            is_point: dir.is_point(i).ok()?,
        })
    }

    /// 最小闭包围区间，包含内部净空。空集返回 None。O(1) 只读。
    pub fn extent(&self) -> Option<AlgebraicProjectedInterval<'_>> {
        let first = self.interval(0)?;
        if self.interval_count() == 1 { return Some(first); }
        Some(AlgebraicProjectedInterval {
            start: first.start, end:self.interval(self.interval_count()-1)?.end, is_point:false,
        })
    }

    /// O(1) 读取外包内部第 i 个非空开间。越界返回 None。
    pub fn gap(&self, i: usize) -> Option<AlgebraicProjectionGap<'_>> {
        Some(AlgebraicProjectionGap { start:self.interval(i)?.end, end:self.interval(i.checked_add(1)?)?.start })
    }
}

/// 依次为区间数、四个有理分量和各端点的起止偏移、每行单点位、记录区。
pub(super) struct Directory<'a> {
    offsets: &'a [u32],
    flags: &'a [u32],
    data: &'a [u32],
}

impl<'a> Directory<'a> {
    pub(super) fn read(words: &'a [u32]) -> Result<Self> {
        let (&count, tail) = words.split_first().ok_or_else(rejected)?;
        let n = count as usize;
        let size = n.checked_mul(2).and_then(|x| x.checked_add(5)).ok_or_else(capacity_error)?;
        let (offsets, tail) = tail.split_at_checked(size).ok_or_else(rejected)?;
        let (flags, data) = tail.split_at_checked(n).ok_or_else(rejected)?;
        require(offsets.first() == Some(&0) && offsets.last() == Some(&word(data.len())?))?;
        Ok(Self {offsets,flags,data})
    }

    pub(super) fn len(&self) -> usize { self.flags.len() }

    fn row(&self, i: usize) -> Result<&'a [u32]> {
        let &[a,b] = self.offsets.get(i..).and_then(|v|v.first_chunk::<2>()).ok_or_else(rejected)?;
        require(a < b)?;
        self.data.get(a as usize..b as usize).ok_or_else(rejected)
    }

    pub(super) fn frame(&self) -> Result<AlgebraicProjectionFrameView<'a>> {
        let get = |i| {
            let row = self.row(i)?;
            read_parts(row,0,word(row.len())?).map(AlgebraicRationalView)
        };
        Ok(AlgebraicProjectionFrameView {origin:[get(0)?,get(1)?], direction:[get(2)?,get(3)?]})
    }

    pub(super) fn interval(&self, i: usize) -> Result<[&'a [u32]; 2]> {
        require(i < self.len())?;
        Ok([self.row(4+2*i)?, self.row(5+2*i)?])
    }

    pub(super) fn is_point(&self, i: usize) -> Result<bool> {
        match self.flags.get(i) { Some(0) => Ok(false), Some(1) => Ok(true), _ => Err(rejected()) }
    }
}
