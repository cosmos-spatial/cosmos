//! 同缓冲详细/一次简化编排；只有成功后才借出前缀。

use crate::{facts::TerminalFailureFacts, FormationFailure as F, FormOutcome, RecordKind, terminal::is_normal_cancellation};
use super::{storage::{Cursor, Line}, core::form_core, append::append_tail,
    context_trigger::form_trigger, context_input::form_input, context_resource::form_resource,
    context_publication::form_publication, text::{END, TRUNCATED, SIMPLIFIED}};

pub const RECORD_CAPACITY: usize = 2048;

/// 在调用者缓冲内形成有限失败记录；有效容量为min(len,2048)。
///
/// 正常取消不修改缓冲。详细失败且尚未输出时同缓冲仅简化一次；普通截断
/// 不进入简化。仅成功前缀可输出，失败残留不承诺为记录；借用不依赖facts。
/// 全部可表示事实与合法借入容量均受支持，无动态分配或业务存储扫描。
/// 时间O(k)、额外空间O(128+20)，k<=2048；调用者另计事实及输出缓冲。
/// 当前线程独占输出，无共享状态，不认证事实真实性或业务终止边界。
pub fn form_failure_record<'b>(facts: &TerminalFailureFacts, output: &'b mut [u8]) -> FormOutcome<'b> {
    let cancelled = is_normal_cancellation(facts);
    if cancelled { return FormOutcome::SuppressedCancellation; }
    let outcome = form_selected(facts, output);
    outcome
}

/// 有限字段按固定次序整行追加；首次可选行放不下即停止全部补充组。
/// 核心及尾部完整才成功，保持0<used<=capacity<=实际缓冲长度。
pub(crate) fn form_detailed(facts: &TerminalFailureFacts, cursor: &mut Cursor<'_>, line: &mut Line, capacity: usize) -> Result<RecordKind, F> {
    let checked = capacity.checked_sub(56);
    let body_limit = match checked {
        Some(limit) => limit,
        None => return Err(F::RequiredCapacity),
    };
    cursor.limit = body_limit;
    let mut step = form_core(facts, cursor, line, false);
    match step {
        Ok(()) => {}
        Err(error) => return Err(error),
    }
    let trigger = &facts.trigger;
    let input = &facts.input;
    let resource = &facts.resource;
    let publication = facts.publication;
    let mut optional = form_trigger(trigger, cursor, line);
    let mut kept = match optional {
        Ok(kept) => kept,
        Err(error) => return Err(error),
    };
    if kept {
        optional = form_input(input, cursor, line);
        kept = match optional {
            Ok(kept) => kept,
            Err(error) => return Err(error),
        };
    }
    if kept {
        optional = form_resource(resource, cursor, line);
        kept = match optional {
            Ok(kept) => kept,
            Err(error) => return Err(error),
        };
    }
    if kept {
        optional = form_publication(publication, cursor, line);
        kept = match optional {
            Ok(kept) => kept,
            Err(error) => return Err(error),
        };
    }
    let truncated = !kept;
    cursor.limit = capacity;
    let kind;
    if truncated {
        step = append_tail(cursor, TRUNCATED);
        match step {
            Ok(()) => {}
            Err(error) => return Err(error),
        }
        kind = RecordKind::Truncated;
    } else {
        kind = RecordKind::Detailed;
    }
    step = append_tail(cursor, END);
    match step {
        Ok(()) => Ok(kind),
        Err(error) => Err(error),
    }
}

/// 详细失败后仅一次调用；省解释副本而保留全部核心和两个错误原因。
pub(crate) fn form_simplified(facts: &TerminalFailureFacts, cursor: &mut Cursor<'_>, line: &mut Line, capacity: usize) -> Result<(), F> {
    let checked = capacity.checked_sub(42);
    let body_limit = match checked {
        Some(limit) => limit,
        None => return Err(F::RequiredCapacity),
    };
    cursor.limit = body_limit;
    let mut step = form_core(facts, cursor, line, true);
    match step {
        Ok(()) => {}
        Err(_) => return step,
    }
    cursor.limit = capacity;
    step = append_tail(cursor, SIMPLIFIED);
    match step {
        Ok(()) => {}
        Err(_) => return step,
    }
    step = append_tail(cursor, END);
    step
}

/// 已排除正常取消的真实形成路径；两个形成调用点均无回环。
pub(crate) fn form_selected<'b>(facts: &TerminalFailureFacts, output: &'b mut [u8]) -> FormOutcome<'b> {
    let output_len = output.len();
    let smaller = output_len < RECORD_CAPACITY;
    let capacity = if smaller { output_len } else { RECORD_CAPACITY };
    let mut cursor = Cursor { output, used: 0, limit: capacity };
    let mut line = Line { bytes: [0; 128], used: 0 };
    let cursor_ref = &mut cursor;
    let line_ref = &mut line;
    let detailed = form_detailed(facts, cursor_ref, line_ref, capacity);
    let kind;
    match detailed {
        Ok(formed_kind) => kind = formed_kind,
        Err(detailed_failure) => {
            cursor_ref.used = 0;
            cursor_ref.limit = capacity;
            let simplified = form_simplified(facts, cursor_ref, line_ref, capacity);
            match simplified {
                Ok(()) => kind = RecordKind::Simplified,
                Err(simplified_failure) => return FormOutcome::NotFormed {
                    detailed: detailed_failure, simplified: simplified_failure,
                },
            }
        }
    }
    let used = cursor.used;
    let moved_output = cursor.output;
    let shared: &[u8] = moved_output;
    let prefix = valid_prefix(shared, used);
    FormOutcome::Formed { bytes: prefix, kind }
}

/// 唯一调用者已证明0<len=used<=capacity<=bytes.len()。
///
/// BEGIN必非空；每次追加先受检算结束、逐字节写入，最后才提交used。
/// 核心失败不发布；详细/简化成功都完整追加END。独占借用期间切片长度
/// 不变，capacity只取原长度与2048的较小值；因此RangeTo索引失败冷链
/// 对全部可表示事实和合法容量不可达。此函数不承担可预期容量检查。
/// 时间和空间O(1)，返回借用与bytes同寿命，无unsafe或panic恢复路径。
pub(crate) fn valid_prefix(bytes: &[u8], len: usize) -> &[u8] {
    &bytes[..len]
}
