/// 圆盘或圆端材料到目标全部真边界的距离在整数纳米刻度上的精确位置。
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum DiskBoundaryGap {
    /// 零直径或空材料，无可量测点对。
    NoPair,
    /// 距离恰为给出的整数纳米值。与边界相遇时为零。
    ExactNm(u32),
    /// 距离严格大于 lower_nm 且严格小于 lower_nm+1。
    BetweenNm { lower_nm:u32 },
    /// 距离严格大于本次查询上限。
    BeyondLimit,
}
