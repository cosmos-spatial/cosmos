//! 公开自持结果及阈值比较，只在同一个受账调用内还原被读标量。
use super::{arena::{Arena, Id}, scalar::Scalar, storage::{self, Layout, layout}};
use crate::error::{capacity_error, observe};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_memory::SharedBuffer;
use cosmos_numeric::IntegerSign;
use cosmos_runtime::ResourceLedger;
use core::{cmp::Ordering, mem::size_of};

pub use storage::AlgebraicMetricExpression;

/// 自持的精确平方距离及有序见证。两个输入的借用在返回时结束。
pub struct PublishedAlgebraicNearestPoints(pub(super) SharedBuffer<u32>);

impl PublishedAlgebraicNearestPoints {
    /// 冻结表达式载荷和共享控制的费用，值本体由拥有者另行计量。
    pub fn allocation_bytes(&self) -> u64 { self.0.allocation_bytes() }

    /// 当前发布的表达式目录长度，五个标量共享其拓扑编号。
    pub fn expression_count(&self) -> u32 { self.0.as_slice()[0] }

    /// 平方纳米值。长度为该值的非负平方根。
    pub fn squared_distance(&self) -> AlgebraicMetricScalar<'_> { self.scalar(0) }

    /// 左操作数上的横、纵坐标，单位为纳米。
    pub fn left(&self) -> [AlgebraicMetricScalar<'_>; 2] { [self.scalar(1), self.scalar(2)] }

    /// 右操作数上的横、纵坐标，单位为纳米。
    pub fn right(&self) -> [AlgebraicMetricScalar<'_>; 2] { [self.scalar(3), self.scalar(4)] }

    /// 非负精确纳米长度。
    pub fn distance_nm(&self) -> AlgebraicMetricDistanceNm<'_> { AlgebraicMetricDistanceNm(self.squared_distance()) }

    fn scalar(&self, index: usize) -> AlgebraicMetricScalar<'_> {
        let ids = layout(&self.0).ids;
        AlgebraicMetricScalar { data: &self.0, ids: [ids[index * 2], ids[index * 2 + 1]] }
    }
}

/// 分子表达式除以严格正的分母表达式。所有符号依据实际非负平方根分支。
#[derive(Clone, Copy)]
pub struct AlgebraicMetricScalar<'a> {
    data: &'a SharedBuffer<u32>,
    ids: [Id; 2],
}

impl<'a> AlgebraicMetricScalar<'a> {
    /// 分子和分母各自的节点编号，节点只能用本结果的表达式访问方法读取。
    pub fn expression_roots(self) -> [u32; 2] { self.ids }

    pub fn expression(self, index: u32) -> Option<AlgebraicMetricExpression<'a>> { layout(self.data).expression(index).ok() }

    /// 比较标量与调用者指定的整数，保留真实等号。
    pub fn compare_integer(self, value: i64) -> Result<Ordering> {
        self.compare_integer_with_cancel(value, CancellationToken::empty())
    }

    pub fn compare_integer_with_cancel(self, value: i64, cancel: CancellationToken<'_>) -> Result<Ordering> {
        self.compare_parts(u128::from(value.unsigned_abs()),
            if value < 0 { IntegerSign::Negative } else { IntegerSign::Positive }, cancel, 0)
    }

    fn compare_parts(self, magnitude: u128, sign: IntegerSign, cancel: CancellationToken<'_>, outer: u64) -> Result<Ordering> {
        observe(cancel)?;
        let borrowed = self.data.allocation_bytes().checked_add(size_of::<PublishedAlgebraicNearestPoints>() as u64)
            .ok_or_else(capacity_error)?;
        let entry = (size_of::<(Self, Layout<'_>, [u128; 4])>() as u64)
            .checked_add(outer).ok_or_else(capacity_error)?;
        let fixed = super::fixed(entry)?;
        let limit = super::super::WORKING_SET_LIMIT;
        let ledger = ResourceLedger::new(borrowed, fixed, limit, limit)?;
        let compare = || -> Result<Ordering> {
            let mut w = Arena::new(&ledger, cancel)?;
            let value = layout(self.data).import(&mut w, self.ids)?;
            let threshold = Scalar([w.integer_parts(magnitude, sign)?, 1]);
            value.compare(&mut w, threshold)
        };
        let result = compare();
        ledger.seal()?;
        let order = result?;
        observe(cancel)?;
        Ok(order)
    }
}

/// 自持点对中的精确非负距离。通过平方值比较整纳米阈值。
#[derive(Clone, Copy)]
pub struct AlgebraicMetricDistanceNm<'a>(AlgebraicMetricScalar<'a>);

impl AlgebraicMetricDistanceNm<'_> {
    pub fn compare_integer_nm(self, threshold: u64) -> Result<Ordering> {
        self.compare_integer_nm_with_cancel(threshold, CancellationToken::empty())
    }

    pub fn compare_integer_nm_with_cancel(self, threshold: u64, cancel: CancellationToken<'_>) -> Result<Ordering> {
        self.compare_integer_nm_with_outer_control(threshold, cancel, 0)
    }

    /// 把上层尚未计量的受控存储纳入原精确比较。
    pub fn compare_integer_nm_with_outer_control(self, threshold: u64, cancel: CancellationToken<'_>, outer: u64) -> Result<Ordering> {
        let value = u128::from(threshold);
        self.0.compare_parts(value * value, IntegerSign::Positive, cancel, outer)
    }
}
