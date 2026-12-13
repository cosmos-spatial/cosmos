use crate::{arc_profile::Root, segment_profile::Parameter};
use cosmos_pointset::Point;

/// 已由检查端按原参数及原路径恢复的行程表达式。
#[derive(Clone, Copy)]
pub enum Source {
    Line([Point; 2], Parameter),
    Circular { center: [i128; 2], u: [i128; 2], w: [i128; 2], root: Root },
}

/// 只接收已经确定单个特征的非恒定表达式。端点直接比较原始整纳米值。
#[derive(Clone, Copy)]
pub enum Image {
    Project { start: [i32; 2], end: [i32; 2] },
    Radial { center: [i32; 2], through: [i32; 2] },
}

/// 两个量必须按同一真点解释。阈值按变体区分纳米和半纳米。
#[derive(Clone, Copy)]
pub enum Measure {
    Target(crate::ClearanceSupport, crate::ClearanceFootKind),
    Threshold(u64),
    /// 两个直径与两倍净距阈值的和。一个单位为半纳米。
    HalfNanometers(u128),
}
