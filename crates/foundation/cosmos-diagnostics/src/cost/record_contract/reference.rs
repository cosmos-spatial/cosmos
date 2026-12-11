//! 独立u128源码对象与DAG参考；不调用生产frame/H/Q求expected。

use std::{collections::BTreeMap, vec::Vec};
use core::mem::size_of;
use crate::{facts::*, FormationFailure as F, RecordKind, FormOutcome, ReportOutcome, StderrOutcome,
    record::storage::{Cursor, Line, EnumText}, ucrt::api::Ucrt};
use cosmos_foundation::{ErrorCode, ErrorStage};
use super::checked;

type U = usize;
type S = &'static [u8];
type M = &'static mut [u8];
type C = Cursor<'static>;
type L = Line;
type T = EnumText;
type R = Result<(),F>;
type R8 = Result<u8,F>;
type RB = Result<bool,F>;
type RK = Result<RecordKind,F>;
type FO = FormOutcome<'static>;
type RO = ReportOutcome;
fn n<X>() -> u128 { size_of::<X>() as u128 }

pub(super) fn held() -> BTreeMap<&'static str,u128> {
    let mut values = BTreeMap::new();
    values.insert("read_byte",
        n::<S>() + n::<U>() + n::<Option<&u8>>() + n::<u8>() + n::<F>() + n::<R8>());
    values.insert("write_byte",
        2 * n::<M>() + n::<U>() + n::<u8>() + n::<Option<&mut u8>>() + n::<&mut u8>() + n::<F>() + n::<R>());
    values.insert("append_bytes",
        2 * n::<M>() + n::<&mut U>() + n::<U>() + n::<S>() + 7 * n::<U>() + 4 * n::<bool>() + n::<Option<U>>() + n::<R8>() + 2 * n::<u8>() + 2 * n::<R>() + n::<F>());
    values.insert("line_append",
        n::<&mut L>() + n::<S>() + n::<M>() + n::<&mut U>() + 2 * n::<R>() + n::<F>());
    values.insert("line_decimal",
        n::<&mut L>() + n::<u64>() + n::<[u8;20]>() + n::<M>() + n::<u64>() + n::<u8>() + 3 * n::<U>() + n::<bool>() + n::<Option<U>>() + 2 * n::<R>() + n::<core::ops::Range<U>>() + 3 * n::<S>() + n::<Option<S>>() + n::<F>());
    values.insert("append_enum_value",
        n::<&mut L>() + n::<T>() + n::<bool>() + n::<Option<u64>>() + 2 * n::<R>() + n::<u64>() + n::<F>());
    values.insert("line_enum",
        n::<&mut L>() + n::<S>() + n::<T>() + n::<bool>() + n::<Option<u64>>() + 2 * n::<R>() + n::<F>());
    values.insert("line_text",
        n::<&mut L>() + 2 * n::<S>() + 2 * n::<R>() + n::<F>());
    values.insert("line_number",
        n::<&mut L>() + n::<S>() + n::<NumberFact>() + n::<u64>() + n::<S>() + 2 * n::<R>() + n::<F>());
    values.insert("line_stage",
        n::<&mut L>() + n::<S>() + n::<&ErrorFacts>() + n::<bool>() + n::<Option<ErrorStage>>() + n::<ErrorStage>() + n::<T>() + n::<Option<u64>>() + n::<S>() + 2 * n::<R>() + n::<F>());
    values.insert("line_index",
        n::<&mut L>() + n::<S>() + n::<&ErrorFacts>() + n::<Option<u64>>() + n::<u64>() + n::<NumberFact>() + 2 * n::<R>() + n::<F>());
    values.insert("append_signed_decimal",
        n::<&mut L>() + n::<i64>() + n::<bool>() + 2 * n::<i128>() + n::<u64>() + 2 * n::<R>() + n::<F>());
    values.insert("line_signed_number",
        n::<&mut L>() + n::<S>() + n::<i64>() + 2 * n::<R>() + n::<F>());
    values.insert("line_position",
        n::<&mut L>() + n::<&Position>() + n::<bool>() + n::<T>() + n::<Option<u64>>() + n::<&u64>() + n::<u64>() + n::<&i64>() + n::<i64>() + 2 * n::<R>() + n::<F>());
    values.insert("append_required",
        n::<&mut C>() + n::<&L>() + n::<core::ops::RangeTo<U>>() + 3 * n::<S>() + n::<Option<S>>() + n::<M>() + n::<&mut U>() + 2 * n::<R>() + n::<F>());
    values.insert("append_optional",
        n::<&mut C>() + n::<&L>() + n::<Option<U>>() + 2 * n::<U>() + n::<bool>() + n::<R>() + n::<F>() + n::<RB>());
    values.insert("append_tail",
        n::<&mut C>() + n::<S>() + n::<M>() + n::<&mut U>() + 2 * n::<R>() + n::<F>());
    values.insert("optional_enum",
        n::<&mut C>() + n::<&mut L>() + n::<S>() + n::<T>() + n::<R>() + n::<&L>() + 2 * n::<RB>() + n::<F>());
    values.insert("optional_number",
        n::<&mut C>() + n::<&mut L>() + n::<S>() + n::<NumberFact>() + n::<R>() + n::<&L>() + 2 * n::<RB>() + n::<F>());
    values.insert("form_core",
        n::<&TerminalFailureFacts>() + n::<&mut C>() + n::<&mut L>() + n::<bool>() + 2 * n::<&ErrorFacts>() + n::<&Cleanup>() + n::<&Position>() + n::<&L>() + n::<T>() + n::<S>() + 2 * n::<R>() + n::<F>());
    values.insert("form_trigger",
        n::<&Trigger>() + n::<&mut C>() + n::<&mut L>() + n::<T>() + 12 * n::<&u64>() + 9 * n::<&NumberFact>() + 12 * n::<u64>() + 2 * n::<&i64>() + 2 * n::<i64>() + n::<NumberFact>() + 2 * n::<RB>() + n::<R>() + n::<bool>() + n::<F>());
    values.insert("form_input",
        n::<&Input>() + n::<&mut C>() + n::<&mut L>() + n::<T>() + 37 * n::<&NumberFact>() + n::<&PropertyDomain>() + n::<&PropertyCoverage>() + n::<&GraphOriginCarrier>() + n::<&GraphReferenceKind>() + n::<PropertyDomain>() + n::<PropertyCoverage>() + n::<GraphOriginCarrier>() + n::<GraphReferenceKind>() + n::<NumberFact>() + 2 * n::<RB>() + n::<bool>() + n::<F>());
    values.insert("form_resource",
        n::<&Resource>() + n::<&mut C>() + n::<&mut L>() + n::<T>() + 14 * n::<&u64>() + 13 * n::<&NumberFact>() + 2 * n::<&LedgerStateFact>() + 2 * n::<&SnapshotMoment>() + 2 * n::<LedgerStateFact>() + 2 * n::<SnapshotMoment>() + n::<u64>() + n::<NumberFact>() + 2 * n::<RB>() + n::<bool>() + n::<F>());
    values.insert("form_publication",
        n::<Publication>() + n::<&mut C>() + n::<&mut L>() + n::<T>() + 2 * n::<RB>() + n::<bool>() + n::<F>());
    values.insert("copy_number_fact",
        n::<&NumberFact>() + n::<&u64>() + n::<u64>() + n::<NumberFact>());
    values.insert("form_detailed",
        n::<&TerminalFailureFacts>() + n::<&mut C>() + n::<&mut L>() + n::<U>() + n::<Option<U>>() + 2 * n::<U>() + n::<R>() + n::<RB>() + 6 * n::<bool>() + n::<RecordKind>() + n::<&Trigger>() + n::<&Input>() + n::<&Resource>() + n::<Publication>() + 7 * n::<F>() + n::<RK>());
    values.insert("form_simplified",
        n::<&TerminalFailureFacts>() + n::<&mut C>() + n::<&mut L>() + n::<U>() + n::<Option<U>>() + 2 * n::<U>() + 2 * n::<R>() + n::<F>());
    values.insert("is_normal_cancellation",
        n::<&TerminalFailureFacts>() + n::<&Cleanup>() + n::<&ErrorFacts>()
        + 2 * n::<ErrorCode>() + 3 * n::<bool>());
    values.insert("form_selected",
        n::<&TerminalFailureFacts>() + 2 * n::<M>() + 3 * n::<U>() + n::<bool>() + n::<C>() + n::<L>() + n::<&mut C>() + n::<&mut L>() + n::<RK>() + 2 * n::<F>() + n::<R>() + 2 * n::<RecordKind>() + 2 * n::<S>() + n::<FO>());
    values.insert("valid_prefix",
        2 * n::<S>() + n::<U>() + n::<core::ops::RangeTo<U>>());
    values.insert("form_failure_record",
        n::<&TerminalFailureFacts>() + n::<M>() + n::<bool>() + 2 * n::<FO>());
    values.insert("report_terminal_failure",
        n::<&TerminalFailureFacts>() + n::<Ucrt>() + n::<&mut Ucrt>() + 2 * n::<RO>());
    values.insert("report_with", n::<&TerminalFailureFacts>() + n::<&mut Ucrt>() + n::<bool>()
        + n::<[u8;2048]>() + n::<M>() + 2 * n::<RO>());
    values.insert("report_in_buffer_with", n::<&TerminalFailureFacts>() + n::<M>() + n::<&mut Ucrt>()
        + n::<FO>() + n::<S>() + n::<RecordKind>() + n::<StderrOutcome>() + 2 * n::<F>() + n::<RO>());
    values.insert("map_operation", n::<Operation>() + n::<T>());
    values.insert("map_site", n::<Site>() + n::<T>());
    values.insert("map_position", n::<&Position>() + n::<T>());
    values.insert("map_publication", n::<Publication>() + n::<T>());
    values.insert("map_cleanup", n::<&Cleanup>() + n::<T>());
    values.insert("map_property_domain", n::<PropertyDomain>() + n::<T>());
    values.insert("map_property_coverage", n::<PropertyCoverage>() + n::<T>());
    values.insert("map_ledger_state", n::<LedgerStateFact>() + n::<T>());
    values.insert("map_snapshot_moment", n::<SnapshotMoment>() + n::<T>());
    values.insert("map_graph_origin_carrier", n::<GraphOriginCarrier>() + n::<T>());
    values.insert("map_graph_reference_kind", n::<GraphReferenceKind>() + n::<T>());
    values.insert("map_trigger", n::<&Trigger>() + n::<T>());
    values.insert("map_input", n::<&Input>() + n::<T>());
    values.insert("map_resource", n::<&Resource>() + n::<T>());
    values.insert("map_error_code", n::<ErrorCode>() + n::<T>());
    values.insert("map_error_stage", n::<ErrorStage>() + n::<T>());
    values.insert("map_module", n::<Module>() + n::<S>());
    values.insert("map_missing", n::<MissingFact>() + n::<S>());
    values
}

/// 本地常量边只供独立参考，未复用生产children或报价结果。
pub(super) fn edges() -> Vec<(&'static str, &'static [&'static str])> {
    std::vec![
        ("read_byte", &["std:get_index"]),
        ("write_byte", &["std:get_mut"]),
        ("append_bytes", &["std:len", "std:checked_add", "read_byte", "write_byte"]),
        ("line_append", &["append_bytes"]),
        ("line_decimal", &["std:checked_sub", "write_byte", "std:range_get", "line_append"]),
        ("append_enum_value", &["line_append", "line_decimal"]),
        ("line_enum", &["line_append", "append_enum_value"]),
        ("line_text", &["line_append"]),
        ("line_number", &["line_append", "line_decimal", "map_missing"]),
        ("line_stage", &["map_error_stage", "map_missing", "line_enum", "line_text"]),
        ("line_index", &["line_number"]),
        ("append_signed_decimal", &["line_append", "line_decimal"]),
        ("line_signed_number", &["line_append", "append_signed_decimal"]),
        ("line_position", &["map_position", "append_enum_value", "line_append", "line_decimal", "append_signed_decimal"]),
        ("append_required", &["std:range_to_get", "append_bytes"]),
        ("append_optional", &["std:checked_add", "append_required"]),
        ("append_tail", &["append_bytes"]),
        ("optional_enum", &["line_enum", "append_optional"]),
        ("optional_number", &["line_number", "append_optional"]),
        ("form_core", &["map_operation", "map_module", "map_site", "map_cleanup", "map_error_code", "line_enum", "line_text", "line_stage", "line_index", "line_position", "append_required", "append_tail"]),
        ("form_trigger", &["map_trigger", "optional_enum", "optional_number", "line_signed_number", "append_optional"]),
        ("form_input", &["map_input", "map_property_domain", "map_property_coverage", "map_graph_origin_carrier", "map_graph_reference_kind", "copy_number_fact", "optional_enum", "optional_number"]),
        ("form_resource", &["map_resource", "map_ledger_state", "map_snapshot_moment", "copy_number_fact", "optional_enum", "optional_number"]),
        ("form_publication", &["map_publication", "optional_enum"]),
        ("copy_number_fact", &[]),
        ("form_detailed", &["std:checked_sub", "form_core", "form_trigger", "form_input", "form_resource", "form_publication", "append_tail"]),
        ("form_simplified", &["std:checked_sub", "form_core", "append_tail"]),
        ("is_normal_cancellation", &[]),
        ("form_selected", &["std:len", "form_detailed", "form_simplified", "valid_prefix"]),
        ("valid_prefix", &["std:range_to_index"]),
        ("form_failure_record", &["is_normal_cancellation", "form_selected"]),
        ("report_in_buffer_with", &["form_selected", "write_worker"]),
        ("report_with", &["is_normal_cancellation", "report_in_buffer_with"]),
        ("report_terminal_failure", &["report_with"]),
    ]
}

pub(super) fn queries() -> BTreeMap<&'static str,u128> {
    let held = held();
    let mut values = BTreeMap::new();
    for (name, value) in checked::standard_nodes() { values.insert(name, value); }
    values.insert("write_worker", checked::backend_worker());
    for (name, value) in &held {
        if name.starts_with("map_") { values.insert(*name, *value); }
    }
    let mut remaining = edges();
    while !remaining.is_empty() {
        let before = remaining.len();
        remaining.retain(|(name, children)| {
            if children.iter().any(|child| !values.contains_key(child)) { return true; }
            let peak = children.iter().map(|child| values[child]).max().unwrap_or(0);
            values.insert(*name, held[name] + peak);
            false
        });
        assert!(remaining.len() < before, "独立DAG存在环或缺失来源");
    }
    values
}

pub(super) fn actual_frames() -> Vec<(&'static str,Option<u64>)> {
    use crate::cost::record_frames as h;
    std::vec![
        ("read_byte", h::read_byte()),
        ("write_byte", h::write_byte()),
        ("append_bytes", h::append_bytes()),
        ("line_append", h::line_append()),
        ("line_decimal", h::line_decimal()),
        ("append_enum_value", h::append_enum_value()),
        ("line_enum", h::line_enum()),
        ("line_text", h::line_text()),
        ("line_number", h::line_number()),
        ("line_stage", h::line_stage()),
        ("line_index", h::line_index()),
        ("append_signed_decimal", h::append_signed_decimal()),
        ("line_signed_number", h::line_signed_number()),
        ("line_position", h::line_position()),
        ("append_required", h::append_required()),
        ("append_optional", h::append_optional()),
        ("append_tail", h::append_tail()),
        ("optional_enum", h::optional_enum()),
        ("optional_number", h::optional_number()),
        ("form_core", h::form_core()),
        ("form_trigger", h::form_trigger()),
        ("form_input", h::form_input()),
        ("form_resource", h::form_resource()),
        ("form_publication", h::form_publication()),
        ("copy_number_fact", h::copy_number_fact()),
        ("form_detailed", h::form_detailed()),
        ("form_simplified", h::form_simplified()),
        ("is_normal_cancellation", h::is_normal_cancellation()),
        ("form_selected", h::form_selected()),
        ("valid_prefix", h::valid_prefix()),
        ("form_failure_record", h::form_failure_record()),
        ("report_terminal_failure", h::report_terminal_failure()),
        ("report_with", h::report_with::<Ucrt>()),
        ("report_in_buffer_with", h::report_in_buffer_with::<Ucrt>()),
    ]
}

pub(super) fn actual_queries() -> Vec<(&'static str,Option<u64>)> {
    use crate::cost::record_query as q;
    std::vec![
        ("map_operation", q::map_operation()),
        ("map_site", q::map_site()),
        ("map_position", q::map_position()),
        ("map_publication", q::map_publication()),
        ("map_cleanup", q::map_cleanup()),
        ("map_property_domain", q::map_property_domain()),
        ("map_property_coverage", q::map_property_coverage()),
        ("map_ledger_state", q::map_ledger_state()),
        ("map_snapshot_moment", q::map_snapshot_moment()),
        ("map_graph_origin_carrier", q::map_graph_origin_carrier()),
        ("map_graph_reference_kind", q::map_graph_reference_kind()),
        ("map_trigger", q::map_trigger()),
        ("map_input", q::map_input()),
        ("map_resource", q::map_resource()),
        ("map_error_code", q::map_error_code()),
        ("map_error_stage", q::map_error_stage()),
        ("map_module", q::map_module()),
        ("map_missing", q::map_missing()),
        ("read_byte", q::read_byte()),
        ("write_byte", q::write_byte()),
        ("append_bytes", q::append_bytes()),
        ("line_append", q::line_append()),
        ("line_decimal", q::line_decimal()),
        ("append_enum_value", q::append_enum_value()),
        ("line_enum", q::line_enum()),
        ("line_text", q::line_text()),
        ("line_number", q::line_number()),
        ("line_stage", q::line_stage()),
        ("line_index", q::line_index()),
        ("append_signed_decimal", q::append_signed_decimal()),
        ("line_signed_number", q::line_signed_number()),
        ("line_position", q::line_position()),
        ("append_required", q::append_required()),
        ("append_optional", q::append_optional()),
        ("append_tail", q::append_tail()),
        ("optional_enum", q::optional_enum()),
        ("optional_number", q::optional_number()),
        ("form_core", q::form_core()),
        ("form_trigger", q::form_trigger()),
        ("form_input", q::form_input()),
        ("form_resource", q::form_resource()),
        ("form_publication", q::form_publication()),
        ("copy_number_fact", q::copy_number_fact()),
        ("form_detailed", q::form_detailed()),
        ("form_simplified", q::form_simplified()),
        ("is_normal_cancellation", q::is_normal_cancellation()),
        ("form_selected", q::form_selected()),
        ("valid_prefix", q::valid_prefix()),
        ("form_failure_record", q::form_failure_record()),
        ("write_worker", q::write_worker::<Ucrt>()),
        ("report_in_buffer_with", q::report_in_buffer_with::<Ucrt>()),
        ("report_with", q::report_with::<Ucrt>()),
        ("report_terminal_failure", q::report_terminal_failure()),
    ]
}
