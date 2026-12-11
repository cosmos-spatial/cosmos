use cosmos_diagnostics::Position;

mod sealed {
    pub trait Sealed {}
    impl Sealed for i32 {}
    impl Sealed for i64 {}
    impl Sealed for u32 {}
    impl Sealed for u64 {}
}

/// 结果索引仅接受 i32、i64、u32 和 u64。符号和宽度在诊断中保持精确值。
///
/// ```compile_fail,E0277
/// use cosmos_pointset_checker::PointSet;
/// let _ = PointSet::default().get(0usize);
/// ```
pub trait PointSetIndex: sealed::Sealed {
    #[doc(hidden)]
    fn in_bounds(self, count: u64) -> Option<u64>;
    #[doc(hidden)]
    fn position(self) -> Position;
}

impl PointSetIndex for i32 {
    fn in_bounds(self, count: u64) -> Option<u64> {
        i64::from(self).in_bounds(count)
    }

    fn position(self) -> Position {
        i64::from(self).position()
    }
}

impl PointSetIndex for i64 {
    fn in_bounds(self, count: u64) -> Option<u64> {
        if self < 0 || i128::from(self) >= i128::from(count) {
            return None;
        }
        u64::try_from(self).ok()
    }

    fn position(self) -> Position {
        Position::SignedResultIndex(self)
    }
}

impl PointSetIndex for u32 {
    fn in_bounds(self, count: u64) -> Option<u64> {
        u64::from(self).in_bounds(count)
    }

    fn position(self) -> Position {
        u64::from(self).position()
    }
}

impl PointSetIndex for u64 {
    fn in_bounds(self, count: u64) -> Option<u64> {
        (self < count).then_some(self)
    }

    fn position(self) -> Position {
        Position::ResultIndex(self)
    }
}
