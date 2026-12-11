//! C 头中只使用固定宽度整数。同一布局可容纳任意 C 输入位模式。
pub(crate) type Handle = u64;
pub(crate) const MAX_FRAGMENTS: usize = 1_048_576;
pub(crate) const MAX_GRID_BATCH: usize = 65_536;
pub(crate) const MAX_POINTS: usize = 10_000_000;
pub(crate) const MAX_POINT_READ: usize = 65_536;
pub(crate) const SEGMENT: u32 = 0;
pub(crate) const ARC_CCW: u32 = 1;
pub(crate) const ARC_CW: u32 = 2;
pub(crate) const CONTOUR_OPEN: u32 = 0;
pub(crate) const CONTOUR_CLOSED: u32 = 1;
pub(crate) const KIND_WIRE: u32 = 3;
pub(crate) const KIND_REGION: u32 = 4;
pub(crate) const MAX_RATIONAL_WORDS: usize = 20;
pub(crate) const MAX_EXACT_WORDS: usize = MAX_FRAGMENTS * 7 * 2 * MAX_RATIONAL_WORDS;
pub(crate) const GRID_MERGED: u32 = 1;
pub(crate) const GRID_COLLAPSED: u32 = 1;
pub(crate) const GRID_FULL_CIRCLE: u32 = 2;
pub(crate) const GRID_CIRCLE_COMPATIBLE: u32 = 4;

#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Point {
    pub x: i32,
    pub y: i32,
}

impl From<Point> for [i32; 2] {
    fn from(point: Point) -> Self {
        [point.x, point.y]
    }
}

#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Fragment {
    pub start: Point,
    pub end: Point,
    pub center: Point,
    pub kind: u32,
}

#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Contour {
    pub first: u32,
    pub count: u32,
}

#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Rational {
    pub sign: i32,
    pub numerator_words: u32,
    pub denominator_words: u32,
}

#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct RationalValue {
    pub number: Rational,
    pub numerator: [u32; MAX_RATIONAL_WORDS],
    pub denominator: [u32; MAX_RATIONAL_WORDS],
}

#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct ExactFragment {
    pub carrier: [Rational; 3],
    pub start: [Rational; 2],
    pub end: [Rational; 2],
    pub kind: u32,
}

#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct ExactContour {
    pub first: u32,
    pub count: u32,
    pub closure: u32,
}

#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct GridSpec {
    pub origin_x_nm: i64,
    pub origin_y_nm: i64,
    pub pitch_nm: u32,
    pub reserved: u32,
}

#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct GridSize {
    pub points: u64,
    pub edges: u64,
}

#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct GridPoint {
    pub x: i64,
    pub y: i64,
    pub exact_point: u64,
    pub source: u64,
    pub flags: u32,
    pub reserved: u32,
}

#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct GridEdge {
    pub start: u64,
    pub end: u64,
    pub center_x: i64,
    pub center_y: i64,
    pub radius: i64,
    pub walk: u64,
    pub next: u64,
    pub left: u64,
    pub right: u64,
    pub kind: u32,
    pub flags: u32,
}
