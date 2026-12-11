//! 严格完整调用DAG；所有项表只在const初始化中构造。

use crate::{facts::*, record::{storage::EnumText, text::TEXT_COST}, ucrt::api::{Backend, Ucrt}};
use cosmos_foundation::{ErrorCode, ErrorStage};
use super::{arithmetic::{frame, size as s}, record_frames as h, record_standard as st};

pub(crate) const fn map_operation() -> Option<u64> {
    frame(&[(1, s::<Operation>()), (1, s::<EnumText>())], &[])
}

pub(crate) const fn map_site() -> Option<u64> {
    frame(&[(1, s::<Site>()), (1, s::<EnumText>())], &[])
}

pub(crate) const fn map_position() -> Option<u64> {
    frame(&[(1, s::<&Position>()), (1, s::<EnumText>())], &[])
}

pub(crate) const fn map_publication() -> Option<u64> {
    frame(&[(1, s::<Publication>()), (1, s::<EnumText>())], &[])
}

pub(crate) const fn map_cleanup() -> Option<u64> {
    frame(&[(1, s::<&Cleanup>()), (1, s::<EnumText>())], &[])
}

pub(crate) const fn map_property_domain() -> Option<u64> {
    frame(&[(1, s::<PropertyDomain>()), (1, s::<EnumText>())], &[])
}

pub(crate) const fn map_property_coverage() -> Option<u64> {
    frame(&[(1, s::<PropertyCoverage>()), (1, s::<EnumText>())], &[])
}

pub(crate) const fn map_ledger_state() -> Option<u64> {
    frame(&[(1, s::<LedgerStateFact>()), (1, s::<EnumText>())], &[])
}

pub(crate) const fn map_snapshot_moment() -> Option<u64> {
    frame(&[(1, s::<SnapshotMoment>()), (1, s::<EnumText>())], &[])
}

pub(crate) const fn map_graph_origin_carrier() -> Option<u64> {
    frame(&[(1, s::<GraphOriginCarrier>()), (1, s::<EnumText>())], &[])
}

pub(crate) const fn map_graph_reference_kind() -> Option<u64> {
    frame(&[(1, s::<GraphReferenceKind>()), (1, s::<EnumText>())], &[])
}

pub(crate) const fn map_trigger() -> Option<u64> {
    frame(&[(1, s::<&Trigger>()), (1, s::<EnumText>())], &[])
}

pub(crate) const fn map_input() -> Option<u64> {
    frame(&[(1, s::<&Input>()), (1, s::<EnumText>())], &[])
}

pub(crate) const fn map_resource() -> Option<u64> {
    frame(&[(1, s::<&Resource>()), (1, s::<EnumText>())], &[])
}

pub(crate) const fn map_error_code() -> Option<u64> {
    frame(&[(1, s::<ErrorCode>()), (1, s::<EnumText>())], &[])
}

pub(crate) const fn map_error_stage() -> Option<u64> {
    frame(&[(1, s::<ErrorStage>()), (1, s::<EnumText>())], &[])
}

pub(crate) const fn map_module() -> Option<u64> {
    frame(&[(1, s::<Module>()), (1, s::<&[u8]>())], &[])
}

pub(crate) const fn map_missing() -> Option<u64> {
    frame(&[(1, s::<MissingFact>()), (1, s::<&[u8]>())], &[])
}

pub(crate) const fn read_byte() -> Option<u64> {
    frame(&[(1, h::read_byte())], &[st::get_index()])
}

pub(crate) const fn write_byte() -> Option<u64> {
    frame(&[(1, h::write_byte())], &[st::get_mut()])
}

pub(crate) const fn append_bytes() -> Option<u64> {
    frame(&[(1, h::append_bytes())], &[super::standard::len(), st::checked_add(), read_byte(), write_byte()])
}

pub(crate) const fn line_append() -> Option<u64> {
    frame(&[(1, h::line_append())], &[append_bytes()])
}

pub(crate) const fn line_decimal() -> Option<u64> {
    frame(&[(1, h::line_decimal())], &[st::checked_sub(), write_byte(), st::range_get(), line_append()])
}

pub(crate) const fn append_enum_value() -> Option<u64> {
    frame(&[(1, h::append_enum_value())], &[line_append(), line_decimal()])
}

pub(crate) const fn line_enum() -> Option<u64> {
    frame(&[(1, h::line_enum())], &[line_append(), append_enum_value()])
}

pub(crate) const fn line_text() -> Option<u64> {
    frame(&[(1, h::line_text())], &[line_append()])
}

pub(crate) const fn line_number() -> Option<u64> {
    frame(&[(1, h::line_number())], &[line_append(), line_decimal(), map_missing()])
}

pub(crate) const fn line_stage() -> Option<u64> {
    frame(&[(1, h::line_stage())], &[map_error_stage(), map_missing(), line_enum(), line_text()])
}

pub(crate) const fn line_index() -> Option<u64> {
    frame(&[(1, h::line_index())], &[line_number()])
}

pub(crate) const fn append_signed_decimal() -> Option<u64> {
    frame(&[(1, h::append_signed_decimal())], &[line_append(), line_decimal()])
}

pub(crate) const fn line_signed_number() -> Option<u64> {
    frame(&[(1, h::line_signed_number())], &[line_append(), append_signed_decimal()])
}

pub(crate) const fn line_position() -> Option<u64> {
    frame(&[(1, h::line_position())], &[map_position(), append_enum_value(), line_append(), line_decimal(), append_signed_decimal()])
}

pub(crate) const fn append_required() -> Option<u64> {
    frame(&[(1, h::append_required())], &[st::range_to_get(), append_bytes()])
}

pub(crate) const fn append_optional() -> Option<u64> {
    frame(&[(1, h::append_optional())], &[st::checked_add(), append_required()])
}

pub(crate) const fn append_tail() -> Option<u64> {
    frame(&[(1, h::append_tail())], &[append_bytes()])
}

pub(crate) const fn optional_enum() -> Option<u64> {
    frame(&[(1, h::optional_enum())], &[line_enum(), append_optional()])
}

pub(crate) const fn optional_number() -> Option<u64> {
    frame(&[(1, h::optional_number())], &[line_number(), append_optional()])
}

pub(crate) const fn form_core() -> Option<u64> {
    frame(&[(1, h::form_core())], &[map_operation(), map_module(), map_site(), map_cleanup(), map_error_code(), line_enum(), line_text(), line_stage(), line_index(), line_position(), append_required(), append_tail()])
}

pub(crate) const fn form_trigger() -> Option<u64> {
    frame(&[(1, h::form_trigger())], &[map_trigger(), optional_enum(), optional_number(), line_signed_number(), append_optional()])
}

pub(crate) const fn form_input() -> Option<u64> {
    frame(&[(1, h::form_input())], &[map_input(), map_property_domain(), map_property_coverage(), map_graph_origin_carrier(), map_graph_reference_kind(), copy_number_fact(), optional_enum(), optional_number()])
}

pub(crate) const fn form_resource() -> Option<u64> {
    frame(&[(1, h::form_resource())], &[map_resource(), map_ledger_state(), map_snapshot_moment(), copy_number_fact(), optional_enum(), optional_number()])
}

pub(crate) const fn form_publication() -> Option<u64> {
    frame(&[(1, h::form_publication())], &[map_publication(), optional_enum()])
}

pub(crate) const fn copy_number_fact() -> Option<u64> {
    frame(&[(1, h::copy_number_fact())], &[])
}

pub(crate) const fn form_detailed() -> Option<u64> {
    frame(&[(1, h::form_detailed())], &[st::checked_sub(), form_core(), form_trigger(), form_input(), form_resource(), form_publication(), append_tail()])
}

pub(crate) const fn form_simplified() -> Option<u64> {
    frame(&[(1, h::form_simplified())], &[st::checked_sub(), form_core(), append_tail()])
}

pub(crate) const fn is_normal_cancellation() -> Option<u64> {
    frame(&[(1, h::is_normal_cancellation())], &[])
}

pub(crate) const fn form_selected() -> Option<u64> {
    frame(&[(1, h::form_selected())], &[super::standard::len(), form_detailed(), form_simplified(), valid_prefix()])
}

pub(crate) const fn valid_prefix() -> Option<u64> {
    frame(&[(1, h::valid_prefix())], &[st::range_to_index()])
}

pub(crate) const fn form_failure_record() -> Option<u64> {
    frame(&[(1, h::form_failure_record())], &[is_normal_cancellation(), form_selected()])
}

pub(crate) const fn write_worker<B: Backend>() -> Option<u64> {
    frame(&[(1, super::frames::worker::<B>())], &super::query::children::<B>())
}

pub(crate) const fn report_in_buffer_with<B: Backend>() -> Option<u64> {
    frame(&[(1, h::report_in_buffer_with::<B>())], &[form_selected(), write_worker::<B>()])
}

pub(crate) const fn report_with<B: Backend>() -> Option<u64> {
    frame(&[(1, h::report_with::<B>())], &[is_normal_cancellation(), report_in_buffer_with::<B>()])
}

pub(crate) const fn report_terminal_failure() -> Option<u64> {
    frame(&[(1, h::report_terminal_failure())], &[report_with::<Ucrt>()])
}

pub(crate) const FORM_CONTROL: Option<u64> = frame(&[(1, TEXT_COST), (1, form_failure_record())], &[]);
pub(crate) const REPORT_CONTROL: Option<u64> = frame(&[(1, TEXT_COST), (1, report_terminal_failure())], &[]);

/// 借用形成器的完整固定控制/静态文字费用；不含调用方输出缓冲和事实本体。
/// 所有参数/局部/完整返回与标准链均计量，非主导None及乘加溢出严格传播。
/// 仅返回const固定值，运行期不建立项表；时间/空间O(1)，机器栈另核。
pub const fn failure_record_control_cost() -> Option<u64> {
    FORM_CONTROL
}

/// safe终止报告完整固定费用，包含内部2048数组，不含调用方事实本体。
/// 固定文字外层计一次；受信CRT内部共享成本与机器栈不含在受控对象费用中。
/// 查询只返回const固定值，无运行期项表、分配、IO或状态，时间/空间O(1)。
pub const fn terminal_failure_report_control_cost() -> Option<u64> {
    REPORT_CONTROL
}
