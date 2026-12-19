use cosmos_intersection::RationalInputLimbs;

/// 直线的精确参数帧，点由 `Q=O+t d` 解释。锚 O 用纳米，向量 d 指定参数单位和顺序。
/// 调用返回前一直借用参数。检查时零方向或非规范有理数返回 `ContractMismatch`。
#[derive(Clone, Copy)]
pub struct LineProjectionFrame<'a>(pub(super) Parameters<'a>);

#[derive(Clone, Copy)]
pub(super) enum Parameters<'a> {
    Integers([i64; 4]),
    Limbs([RationalInputLimbs<'a>; 4]),
}

impl<'a> LineProjectionFrame<'a> {
    /// 外部幅值可能借自同一份输入，供调用方合并实际借用地址。
    pub(crate) fn borrowed_limbs(self) -> Option<[RationalInputLimbs<'a>; 4]> {
        match self.0 { Parameters::Limbs(inputs) => Some(inputs), Parameters::Integers(_) => None }
    }

    /// 分子、正分母按小端 u32 幅值，必须既约且无高零。零写作空分子及分母 [1]。
    /// 幅值可为任意有限位长，执行时检查借用及计算预算。
    pub const fn from_limbs(origin: [RationalInputLimbs<'a>; 2], direction: [RationalInputLimbs<'a>; 2]) -> Self {
        Self(Parameters::Limbs([origin[0], origin[1], direction[0], direction[1]]))
    }

    /// 以整值给定同一参数帧。
    pub const fn from_integers(origin: [i64; 2], direction: [i64; 2]) -> Self {
        Self(Parameters::Integers([origin[0], origin[1], direction[0], direction[1]]))
    }
}
