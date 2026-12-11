//! 可靠资源投影的固定有序字段；不接入Runtime对象或第二账本。

use crate::{FormationFailure as F, facts::*};
use super::{storage::{Cursor, Line}, append::{optional_enum, optional_number}, context::copy_number_fact,
    mapping_context::{map_resource, map_ledger_state, map_snapshot_moment}, text::*};

/// 所有变体的具名匹配引用保守求和；完整分类、u64和NumberFact各复用实际槽。
/// D仅显示提供者可靠计划，不从U-E推导；时间O(k)、额外空间O(1)。
pub(crate) fn form_resource(resource: &Resource, cursor: &mut Cursor<'_>, line: &mut Line) -> Result<bool, F> {
    let mut text = map_resource(resource);
    let mut number;
    let mut value;
    let mut step;
        step = optional_enum(cursor, line, LABEL_RESOURCE, text);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
    match resource {
        Resource::Planned { borrowed, control, payload, reserved, limit } => {
        number = copy_number_fact(borrowed);
        step = optional_number(cursor, line, LABEL_PLAN_BORROWED, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
        number = copy_number_fact(control);
        step = optional_number(cursor, line, LABEL_PLAN_CONTROL, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
        number = copy_number_fact(payload);
        step = optional_number(cursor, line, LABEL_PLAN_PAYLOAD, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
        number = copy_number_fact(reserved);
        step = optional_number(cursor, line, LABEL_PLAN_RESERVED, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
        number = copy_number_fact(limit);
        step = optional_number(cursor, line, LABEL_PLAN_LIMIT, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
        }
        Resource::Observed { state, moment, borrowed, control, used, pending, reserved, high_water, limit, current_request } => {
            let state_value = match state {
                LedgerStateFact::Open => LedgerStateFact::Open,
                LedgerStateFact::Sealed => LedgerStateFact::Sealed,
                LedgerStateFact::ClosedWithResult => LedgerStateFact::ClosedWithResult,
            };
            text = map_ledger_state(state_value);
        step = optional_enum(cursor, line, LABEL_LEDGER_STATE, text);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
            let moment_value = match moment {
                SnapshotMoment::AtFailure => SnapshotMoment::AtFailure,
                SnapshotMoment::AfterCleanup => SnapshotMoment::AfterCleanup,
            };
            text = map_snapshot_moment(moment_value);
        step = optional_enum(cursor, line, LABEL_SNAPSHOT_MOMENT, text);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
            value = *borrowed;
            number = NumberFact::Known(value);
        step = optional_number(cursor, line, LABEL_LEDGER_B, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
            value = *control;
            number = NumberFact::Known(value);
        step = optional_number(cursor, line, LABEL_LEDGER_E, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
            value = *used;
            number = NumberFact::Known(value);
        step = optional_number(cursor, line, LABEL_LEDGER_U, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
            value = *pending;
            number = NumberFact::Known(value);
        step = optional_number(cursor, line, LABEL_LEDGER_P, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
            value = *reserved;
            number = NumberFact::Known(value);
        step = optional_number(cursor, line, LABEL_LEDGER_R, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
            value = *high_water;
            number = NumberFact::Known(value);
        step = optional_number(cursor, line, LABEL_LEDGER_H, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
            value = *limit;
            number = NumberFact::Known(value);
        step = optional_number(cursor, line, LABEL_LEDGER_L, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
        number = copy_number_fact(current_request);
        step = optional_number(cursor, line, LABEL_CURRENT_REQUEST, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
        }
        Resource::WorkingSetPlan { borrowed, control, dynamic_peak, reserved, limit } => {
        number = copy_number_fact(borrowed);
        step = optional_number(cursor, line, LABEL_PLAN_BORROWED, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
        number = copy_number_fact(control);
        step = optional_number(cursor, line, LABEL_PLAN_CONTROL, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
        number = copy_number_fact(dynamic_peak);
        step = optional_number(cursor, line, LABEL_DYNAMIC_PEAK, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
        number = copy_number_fact(reserved);
        step = optional_number(cursor, line, LABEL_PLAN_RESERVED, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
        number = copy_number_fact(limit);
        step = optional_number(cursor, line, LABEL_PLAN_LIMIT, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
        }
        Resource::ObservedWithPlan { state, moment, borrowed, control, used, pending, reserved, high_water, limit, current_request, planned_dynamic_peak } => {
            let state_value = match state {
                LedgerStateFact::Open => LedgerStateFact::Open,
                LedgerStateFact::Sealed => LedgerStateFact::Sealed,
                LedgerStateFact::ClosedWithResult => LedgerStateFact::ClosedWithResult,
            };
            text = map_ledger_state(state_value);
        step = optional_enum(cursor, line, LABEL_LEDGER_STATE, text);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
            let moment_value = match moment {
                SnapshotMoment::AtFailure => SnapshotMoment::AtFailure,
                SnapshotMoment::AfterCleanup => SnapshotMoment::AfterCleanup,
            };
            text = map_snapshot_moment(moment_value);
        step = optional_enum(cursor, line, LABEL_SNAPSHOT_MOMENT, text);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
            value = *borrowed;
            number = NumberFact::Known(value);
        step = optional_number(cursor, line, LABEL_LEDGER_B, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
            value = *control;
            number = NumberFact::Known(value);
        step = optional_number(cursor, line, LABEL_LEDGER_E, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
            value = *used;
            number = NumberFact::Known(value);
        step = optional_number(cursor, line, LABEL_LEDGER_U, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
            value = *pending;
            number = NumberFact::Known(value);
        step = optional_number(cursor, line, LABEL_LEDGER_P, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
            value = *reserved;
            number = NumberFact::Known(value);
        step = optional_number(cursor, line, LABEL_LEDGER_R, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
            value = *high_water;
            number = NumberFact::Known(value);
        step = optional_number(cursor, line, LABEL_LEDGER_H, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
            value = *limit;
            number = NumberFact::Known(value);
        step = optional_number(cursor, line, LABEL_LEDGER_L, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
        number = copy_number_fact(current_request);
        step = optional_number(cursor, line, LABEL_CURRENT_REQUEST, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
        number = copy_number_fact(planned_dynamic_peak);
        step = optional_number(cursor, line, LABEL_DYNAMIC_PEAK, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
        }
        Resource::Unavailable | Resource::NotApplicable => {}
    }
    Ok(true)
}
