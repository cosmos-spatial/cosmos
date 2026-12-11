//! 已观察触发检查的固定字段；不从ErrorCode反推操作数。

use crate::{FormationFailure as F, facts::*};
use super::{storage::{Cursor, Line}, append::{append_optional, optional_enum, optional_number}, line::line_signed_number, mapping_context::map_trigger, text::*};

/// 借用匹配并复制有限标量，不建立字段数组；时间O(k)、额外空间O(1)。
pub(crate) fn form_trigger(trigger: &Trigger, cursor: &mut Cursor<'_>, line: &mut Line) -> Result<bool, F> {
    let text = map_trigger(trigger);
    let mut number;
    let mut step;
        step = optional_enum(cursor, line, LABEL_TRIGGER, text);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
    match trigger {
        Trigger::CoordinateRange { x, y, axis_limit } => {
            line_signed_number(line, LABEL_RAW_X, *x)?;
            if !append_optional(cursor, line)? { return Ok(false); }
            line_signed_number(line, LABEL_RAW_Y, *y)?;
            if !append_optional(cursor, line)? { return Ok(false); }
            return optional_number(cursor, line, LABEL_AXIS_ABS_LIMIT, NumberFact::Known(*axis_limit));
        }
        Trigger::CheckedAddOverflow { left, right } | Trigger::CheckedMultiplyOverflow { left, right } => {
            number = NumberFact::Known(*left);
        step = optional_number(cursor, line, LABEL_LEFT, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
            number = NumberFact::Known(*right);
        step = optional_number(cursor, line, LABEL_RIGHT, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
        }
        Trigger::BitCapacity { actual, allowed } => {
            number = match actual {
                NumberFact::Known(value) => NumberFact::Known(*value),
                NumberFact::Unavailable => NumberFact::Unavailable,
                NumberFact::NotApplicable => NumberFact::NotApplicable,
            };
        step = optional_number(cursor, line, LABEL_ACTUAL_BITS, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
            number = match allowed {
                NumberFact::Known(value) => NumberFact::Known(*value),
                NumberFact::Unavailable => NumberFact::Unavailable,
                NumberFact::NotApplicable => NumberFact::NotApplicable,
            };
        step = optional_number(cursor, line, LABEL_ALLOWED_BITS, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
        }
        Trigger::SlotCapacity { actual, allowed } => {
            number = match actual {
                NumberFact::Known(value) => NumberFact::Known(*value),
                NumberFact::Unavailable => NumberFact::Unavailable,
                NumberFact::NotApplicable => NumberFact::NotApplicable,
            };
        step = optional_number(cursor, line, LABEL_ACTUAL_SLOTS, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
            number = match allowed {
                NumberFact::Known(value) => NumberFact::Known(*value),
                NumberFact::Unavailable => NumberFact::Unavailable,
                NumberFact::NotApplicable => NumberFact::NotApplicable,
            };
        step = optional_number(cursor, line, LABEL_ALLOWED_SLOTS, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
        }
        Trigger::ElementCount { actual, allowed } => {
            number = match actual {
                NumberFact::Known(value) => NumberFact::Known(*value),
                NumberFact::Unavailable => NumberFact::Unavailable,
                NumberFact::NotApplicable => NumberFact::NotApplicable,
            };
        step = optional_number(cursor, line, LABEL_ACTUAL_ELEMENTS, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
            number = match allowed {
                NumberFact::Known(value) => NumberFact::Known(*value),
                NumberFact::Unavailable => NumberFact::Unavailable,
                NumberFact::NotApplicable => NumberFact::NotApplicable,
            };
        step = optional_number(cursor, line, LABEL_ALLOWED_ELEMENTS, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
        }
        Trigger::ByteBudget { requested, available } => {
            number = match requested {
                NumberFact::Known(value) => NumberFact::Known(*value),
                NumberFact::Unavailable => NumberFact::Unavailable,
                NumberFact::NotApplicable => NumberFact::NotApplicable,
            };
        step = optional_number(cursor, line, LABEL_REQUESTED, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
            number = match available {
                NumberFact::Known(value) => NumberFact::Known(*value),
                NumberFact::Unavailable => NumberFact::Unavailable,
                NumberFact::NotApplicable => NumberFact::NotApplicable,
            };
        step = optional_number(cursor, line, LABEL_AVAILABLE, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
        }
        Trigger::AllocationRequest { bytes } => {
            number = match bytes {
                NumberFact::Known(value) => NumberFact::Known(*value),
                NumberFact::Unavailable => NumberFact::Unavailable,
                NumberFact::NotApplicable => NumberFact::NotApplicable,
            };
        step = optional_number(cursor, line, LABEL_ALLOCATION, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
        }
        Trigger::Unavailable | Trigger::NotApplicable | Trigger::CandidateCheck | Trigger::ZeroDivisor => {}
    }
    Ok(true)
}
