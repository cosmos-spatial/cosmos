//! 必须完整保留的核心；实际清理错误属于核心，取消不能遮蔽它。

use crate::{FormationFailure as F, facts::*};
use super::{storage::{Cursor, Line}, append::{append_required, append_tail},
    line::{line_enum, line_text, line_stage, line_index, line_position},
    mapping_location::{map_operation, map_module, map_site, map_cleanup},
    mapping_error::map_error_code, text::*};

/// 按固定顺序形成核心；simple仅省闭合分类的中文解释副本。
/// 原因及清理错误原因始终保留中文/完整ErrorCode；不读取业务存储。
/// 每行先完整形成再追加，失败不发布；时间O(k)、额外空间O(1)，k为有限核心字节数。
pub(crate) fn form_core(facts: &TerminalFailureFacts, cursor: &mut Cursor<'_>, line: &mut Line, simple: bool) -> Result<(), F> {
    let original = &facts.original;
    let cleanup = &facts.cleanup;
    let position = &facts.position;
    let mut text;
    let module;
    let mut row;
    let mut step;
    step = append_tail(cursor, BEGIN);
    match step {
        Ok(()) => {}
        Err(_) => return step,
    }
    text = map_error_code(original.error.code);
    step = line_enum(line, LABEL_REASON, text, false, Some(original.error.code as u64));
    match step {
        Ok(()) => {}
        Err(_) => return step,
    }
    row = &*line;
    step = append_required(cursor, row);
    match step {
        Ok(()) => {}
        Err(_) => return step,
    }
    text = map_operation(facts.operation);
    step = line_enum(line, LABEL_OPERATION, text, simple, None);
    match step {
        Ok(()) => {}
        Err(_) => return step,
    }
    row = &*line;
    step = append_required(cursor, row);
    match step {
        Ok(()) => {}
        Err(_) => return step,
    }
    module = map_module(facts.module);
    step = line_text(line, LABEL_MODULE, module);
    match step {
        Ok(()) => {}
        Err(_) => return step,
    }
    row = &*line;
    step = append_required(cursor, row);
    match step {
        Ok(()) => {}
        Err(_) => return step,
    }
    text = map_site(facts.site);
    step = line_enum(line, LABEL_SITE, text, simple, None);
    match step {
        Ok(()) => {}
        Err(_) => return step,
    }
    row = &*line;
    step = append_required(cursor, row);
    match step {
        Ok(()) => {}
        Err(_) => return step,
    }
    step = line_stage(line, LABEL_STAGE, original, simple);
    match step {
        Ok(()) => {}
        Err(_) => return step,
    }
    row = &*line;
    step = append_required(cursor, row);
    match step {
        Ok(()) => {}
        Err(_) => return step,
    }
    step = line_index(line, LABEL_INDEX, original);
    match step {
        Ok(()) => {}
        Err(_) => return step,
    }
    row = &*line;
    step = append_required(cursor, row);
    match step {
        Ok(()) => {}
        Err(_) => return step,
    }
    step = line_position(line, position, simple);
    match step {
        Ok(()) => {}
        Err(_) => return step,
    }
    row = &*line;
    step = append_required(cursor, row);
    match step {
        Ok(()) => {}
        Err(_) => return step,
    }
    text = map_cleanup(cleanup);
    step = line_enum(line, LABEL_CLEANUP, text, simple, None);
    match step {
        Ok(()) => {}
        Err(_) => return step,
    }
    row = &*line;
    step = append_required(cursor, row);
    match step {
        Ok(()) => {}
        Err(_) => return step,
    }
    match cleanup {
        Cleanup::ErrorReturned(error) => {
            text = map_error_code(error.error.code);
            step = line_enum(line, LABEL_CLEANUP_ERROR, text, false, Some(error.error.code as u64));
    match step {
        Ok(()) => {}
        Err(_) => return step,
    }
            row = &*line;
            step = append_required(cursor, row);
    match step {
        Ok(()) => {}
        Err(_) => return step,
    }
            step = line_stage(line, LABEL_CLEANUP_STAGE, error, simple);
    match step {
        Ok(()) => {}
        Err(_) => return step,
    }
            row = &*line;
            step = append_required(cursor, row);
    match step {
        Ok(()) => {}
        Err(_) => return step,
    }
            step = line_index(line, LABEL_CLEANUP_INDEX, error);
    match step {
        Ok(()) => {}
        Err(_) => return step,
    }
            row = &*line;
            step = append_required(cursor, row);
    match step {
        Ok(()) => {}
        Err(_) => return step,
    }
        }
        _ => {}
    }
    Ok(())
}
