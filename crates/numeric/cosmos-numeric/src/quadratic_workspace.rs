//! 二次比较的初始化独占借用槽及全入口写前检查。
use crate::{QuadraticComparisonCapacity, RationalWorkspace, RationalRef,
    rational_operation_capacity::component_bits};
use cosmos_foundation::{Error, ErrorCode, Result};

/// 一个有理槽的两个初始化独占幅值区；不拥有底层存储。
pub struct RationalSlot<'a> {
    pub numerator: &'a mut [u32],
    pub denominator: &'a mut [u32],
}

/// C0～C8 对应 p、p²、p²+b、v、w、w²、w²b 与辅助平方、差。
/// 各片及 R0～R7 相互独占且与活输入分离；安全借用维持该不变量。
/// 仅借已初始化切片；成功结果为标量，不借任何槽；失败槽可脏，结束失败路径后复用。
/// 不分配或建立 owner；同一区一次只供一个调用，独立区无共享可写状态。
pub struct QuadraticWorkspace<'a> {
    pub comparisons: [RationalSlot<'a>; 9],
    pub arithmetic: RationalWorkspace<'a>,
}

impl<'a> QuadraticWorkspace<'a> {
    /// 依许可借用已初始化字缓冲的完整布局。短区在写入前拒绝。
    /// 时间和控制空间 O(1)，尾部不访问。此函数不取得所有权或占用许可。
    pub fn from_buffer(buffer: &'a mut [u32], capacity: &QuadraticComparisonCapacity) -> Result<Self> {
        if buffer.len() < capacity.amplitude_layout().capacity() {
            return Err(Error::new(ErrorCode::InternalInvariantViolation));
        }
        let c = capacity.comparison_capacity().limb_capacity();
        let r = capacity.workspace_capacity().limb_capacity();
        let (comparison, work) = buffer.split_at_mut(c * 18);
        let mut slices = comparison.chunks_exact_mut(c);
        let comparisons = core::array::from_fn(|_| RationalSlot {
            numerator: slices.next().expect("比较分区已预检"),
            denominator: slices.next().expect("比较分区已预检"),
        });
        let mut words = work.chunks_exact_mut(r);
        Ok(Self {
            comparisons,
            arithmetic: RationalWorkspace {
                r0: words.next().expect("工作分区已预检"), r1: words.next().expect("工作分区已预检"),
                r2: words.next().expect("工作分区已预检"), r3: words.next().expect("工作分区已预检"),
                r4: words.next().expect("工作分区已预检"), r5: words.next().expect("工作分区已预检"),
                r6: words.next().expect("工作分区已预检"), r7: words.next().expect("工作分区已预检"),
            },
        })
    }
}

pub(crate) fn check_input(input: &RationalRef<'_, '_>, capacity: &QuadraticComparisonCapacity) -> Result<()> {
    if component_bits(input) > capacity.input_max_bits() {
        return Err(Error::new(ErrorCode::InternalInvariantViolation));
    }
    Ok(())
}

/// 读描述，写前核全部 26 片的完整初始化长度；数学许可在受控容量及各原语另核。
/// O(1)，无元素读取、分配或共享写；取消由执行入口优先观察。
pub(crate) fn check_storage(workspace: &QuadraticWorkspace<'_>, capacity: &QuadraticComparisonCapacity) -> Result<()> {
    let c = capacity.comparison_capacity().limb_capacity();
    for slot in &workspace.comparisons {
        if slot.numerator.len() < c || slot.denominator.len() < c {
            return Err(Error::new(ErrorCode::InternalInvariantViolation));
        }
    }
    let r = &workspace.arithmetic;
    for slot in [&*r.r0, &*r.r1, &*r.r2, &*r.r3, &*r.r4, &*r.r5, &*r.r6, &*r.r7] {
        if slot.len() < capacity.workspace_capacity().limb_capacity() {
            return Err(Error::new(ErrorCode::InternalInvariantViolation));
        }
    }
    Ok(())
}

/// 顺序重借八槽，结果不借此区；生命周期由本次可写借用截短。
pub(crate) fn reborrow<'s>(work: &'s mut RationalWorkspace<'_>) -> RationalWorkspace<'s> {
    RationalWorkspace { r0: &mut *work.r0, r1: &mut *work.r1, r2: &mut *work.r2,
        r3: &mut *work.r3, r4: &mut *work.r4, r5: &mut *work.r5, r6: &mut *work.r6, r7: &mut *work.r7 }
}
