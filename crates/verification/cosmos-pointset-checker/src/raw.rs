/// 原样保存两个 i32 源坐标；默认值为零记录，坐标范围由构造入口检查。
///
/// ```compile_fail,E0308
/// use cosmos_pointset_checker::RawPoint32;
/// let _ = RawPoint32::new(1.0f64, 2i32);
/// ```
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[repr(C)]
pub struct RawPoint32 {
    x: i32,
    y: i32,
}

impl RawPoint32 {
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    pub const fn x(self) -> i32 {
        self.x
    }

    pub const fn y(self) -> i32 {
        self.y
    }
}

/// 原样保存两个 i64 源坐标；默认值为零记录，坐标范围由构造入口检查。
///
/// ```compile_fail,E0308
/// use cosmos_pointset_checker::RawPoint64;
/// let _ = RawPoint64::new(1i32, 2i64);
/// ```
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[repr(C)]
pub struct RawPoint64 {
    x: i64,
    y: i64,
}

impl RawPoint64 {
    pub const fn new(x: i64, y: i64) -> Self {
        Self { x, y }
    }

    pub const fn x(self) -> i64 {
        self.x
    }

    pub const fn y(self) -> i64 {
        self.y
    }
}
