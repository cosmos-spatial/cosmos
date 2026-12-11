//! 完整类型缩写及const记号；全部只供编译期消费，不增加行为父。
use cosmos_foundation::{Error, ErrorCode, CancellationState, CancellationToken};
use crate::{IntegerRef, NaturalRef, NaturalCapacity, PreparedRational, Rational};
use cosmos_memory::{BufferLayout, SharedControlLayout};
use super::super::types::*;
pub(super) use crate::cost::arithmetic::{frame, size};

pub(super) type Z = Error;
pub(super) type EC = ErrorCode;
pub(super) type A = [u32;4];
pub(super) type T = CancellationToken<'static>;
pub(super) type OS = Option<&'static CancellationState>;
pub(super) type I = IntegerRef<'static>;
pub(super) type N = NaturalRef<'static>;
pub(super) type C = NaturalCapacity;
pub(super) type X = BufferLayout<u32>;
pub(super) type CL = SharedControlLayout<u32>;
pub(super) type P = PreparedRational<'static>;
pub(super) type V = Rational;
pub(super) type IF = RationalCreationInputFacts;
pub(super) type PF = RationalCreationPlanningFacts;
pub(super) type BG = RationalCreationBudget;
pub(super) type F = RationalCreationFailure;
pub(super) type C4 = (C,C,C,C);
pub(super) type X2 = (X,X);
pub(super) type B3 = (I,I,BG);
pub(super) type R<Y> = core::result::Result<Y,Z>;
pub(super) type CR<Y> = CreationResult<Y>;

/// 一个received、臂matched与外层target；完整类型而非字段和。仅const，O(1)。
pub(super) const fn r<Y>() -> Option<u64> {
    frame(&[(1,size::<R<Y>>()),(2,size::<Y>()),(1,size::<Z>())], &[])
}
/// F已由子父完整返回，不另组装；仅const，O(1)。
pub(super) const fn f<Y>() -> Option<u64> {
    frame(&[(1,size::<CR<Y>>()),(2,size::<Y>()),(1,size::<F>())], &[])
}
/// Option、两个成功槽及None的EC/Z；零尺寸项仍严格消费。仅const，O(1)。
pub(super) const fn o<Y>() -> Option<u64> {
    frame(&[(1,size::<Option<Y>>()),(2,size::<Y>()),(1,size::<EC>()),(1,size::<Z>())], &[])
}
/// 本层新失败的四分类及完整F；原Error由调用位置另计。仅const，O(1)。
pub(super) const fn w() -> Option<u64> {
    frame(&[(1,size::<cosmos_diagnostics::Module>()),(1,size::<cosmos_diagnostics::Site>()),
        (1,size::<cosmos_diagnostics::Position>()),(1,size::<cosmos_diagnostics::Trigger>()),(1,size::<F>())], &[])
}

/// 固定15来源单一顺序；i128四父与owning静态投影保持真实单源。仅const，O(1)。
pub(super) const fn called() -> [Option<u64>;15] {
    [crate::cost::i128_input_control_cost(), crate::natural_representation_control_cost(),
        crate::integer_representation_control_cost(), crate::rational_normalization_control_cost(),
        cosmos_memory::buffer_layout_allocation_bytes_control_cost::<u32>(),
        cosmos_memory::shared_control_layout_control_cost::<u32>(), cosmos_foundation::error_new_control_cost(),
        cosmos_foundation::checked_usize_to_u64_control_cost(), cosmos_foundation::checked_u64_binary_control_cost(),
        cosmos_foundation::cancellation_token_creation_control_cost(), cosmos_runtime::resource_entry_static_control_cost::<u32>(),
        crate::rational::owning::cost::rational_owning_creation_preflight_control_cost(),
        cosmos_diagnostics::terminal_failure_report_control_cost(),
        frame(&[(1,size::<I>()),(1,size::<()>())],&[]), size::<usize>()]
}
