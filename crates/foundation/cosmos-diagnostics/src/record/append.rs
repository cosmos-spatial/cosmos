//! 整行追加：首个放不下的可选行只返回false，不写半行。

use crate::{FormationFailure as F, facts::NumberFact};
use super::{storage::{Cursor, Line, EnumText}, bytes::append_bytes, line::{line_enum, line_number}};

/// 行前缀通过受检get取得；逻辑行长超过实际数组时分类失败。
pub(crate) fn append_required(cursor: &mut Cursor<'_>, line: &Line) -> Result<(), F> {
    let range = ..line.used;
    let view: &[u8] = &line.bytes;
    let selected = view.get(range);
    let prefix = match selected {
        Some(prefix) => prefix,
        None => return Err(F::StorageInvariant),
    };
    let output = &mut *cursor.output;
    let used = &mut cursor.used;
    let step = append_bytes(output, used, cursor.limit, prefix);
    step
}

/// 整行放不下不修改缓冲；成功维持used<=limit，时间O(n)、额外空间O(1)。
pub(crate) fn append_optional(cursor: &mut Cursor<'_>, line: &Line) -> Result<bool, F> {
    let checked = cursor.used.checked_add(line.used);
    let end = match checked {
        Some(end) => end,
        None => return Err(F::ArithmeticCapacity),
    };
    let fits = end <= cursor.limit;
    if !fits { return Ok(false); }
    let step = append_required(cursor, line);
    match step {
        Ok(()) => Ok(true),
        Err(error) => Err(error),
    }
}

/// 必须尾部使用同一受检追加，不建立另一缓冲或输出残留。
pub(crate) fn append_tail(cursor: &mut Cursor<'_>, text: &[u8]) -> Result<(), F> {
    let output = &mut *cursor.output;
    let used = &mut cursor.used;
    let step = append_bytes(output, used, cursor.limit, text);
    step
}

/// 在同一行暂存中形成静态分类，再按完整行决定是否保留。
pub(crate) fn optional_enum(cursor: &mut Cursor<'_>, line: &mut Line, label: &[u8], text: EnumText) -> Result<bool, F> {
    let formed = line_enum(line, label, text, false, None);
    match formed {
        Ok(()) => {}
        Err(error) => return Err(error),
    }
    let row = &*line;
    let step = append_optional(cursor, row);
    step
}

/// 在同一行暂存中形成完整数字/缺失标记，再按完整行保留。
pub(crate) fn optional_number(cursor: &mut Cursor<'_>, line: &mut Line, label: &[u8], number: NumberFact) -> Result<bool, F> {
    let formed = line_number(line, label, number);
    match formed {
        Ok(()) => {}
        Err(error) => return Err(error),
    }
    let row = &*line;
    let step = append_optional(cursor, row);
    step
}
