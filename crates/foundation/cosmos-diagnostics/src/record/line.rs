//! 完整行形成；每行复位逻辑长度，结构字节只由模板提供。

use cosmos_foundation::ErrorStage;
use crate::{FormationFailure as F, facts::*};
use super::{storage::{Line, EnumText}, bytes::line_append, decimal::line_decimal,
    mapping_error::{map_error_stage, map_missing}, mapping_location::map_position, text::*};

/// 追加闭合枚举值；简化只省解释副本，完整限定名和分类数值保持。
/// 无外部文本，最多固定若干追加；时间 O(n)、额外空间 O(1)，n为静态字节数。
pub(crate) fn append_enum_value(line: &mut Line, text: EnumText, simple: bool, code: Option<u64>) -> Result<(), F> {
    let mut step;
    if !simple {
    step = line_append(line, text.chinese);
    match step {
        Ok(()) => {}
        Err(_) => return step,
    }
    step = line_append(line, OPEN);
    match step {
        Ok(()) => {}
        Err(_) => return step,
    }
    }
    step = line_append(line, text.qualified);
    match step {
        Ok(()) => {}
        Err(_) => return step,
    }
    match code {
        Some(value) => {
    step = line_append(line, EQUAL);
    match step {
        Ok(()) => {}
        Err(_) => return step,
    }
    step = line_decimal(line, value);
    match step {
        Ok(()) => {}
        Err(_) => return step,
    }
        }
        None => {}
    }
    if !simple {
    step = line_append(line, CLOSE);
    match step {
        Ok(()) => {}
        Err(_) => return step,
    }
    }
    Ok(())
}

/// 形成标签、枚举及LF的完整行；复用同一暂存，无共享状态或保留借用。
pub(crate) fn line_enum(line: &mut Line, label: &[u8], text: EnumText, simple: bool, code: Option<u64>) -> Result<(), F> {
    line.used = 0;
    let mut step;
    step = line_append(line, label);
    match step {
        Ok(()) => {}
        Err(_) => return step,
    }
    step = line_append(line, COLON);
    match step {
        Ok(()) => {}
        Err(_) => return step,
    }
    step = append_enum_value(line, text, simple, code);
    match step {
        Ok(()) => {}
        Err(_) => return step,
    }
    step = line_append(line, LF);
    match step {
        Ok(()) => {}
        Err(_) => return step,
    }
    Ok(())
}

/// 形成静态文本完整行；只有内部闭合字节常量可到达此私有函数。
pub(crate) fn line_text(line: &mut Line, label: &[u8], text: &[u8]) -> Result<(), F> {
    line.used = 0;
    let mut step;
    step = line_append(line, label);
    match step {
        Ok(()) => {}
        Err(_) => return step,
    }
    step = line_append(line, COLON);
    match step {
        Ok(()) => {}
        Err(_) => return step,
    }
    step = line_append(line, text);
    match step {
        Ok(()) => {}
        Err(_) => return step,
    }
    step = line_append(line, LF);
    match step {
        Ok(()) => {}
        Err(_) => return step,
    }
    Ok(())
}

/// 真实零、未取得、不适用分别形成；数值不分组、不截断。
pub(crate) fn line_number(line: &mut Line, label: &[u8], number: NumberFact) -> Result<(), F> {
    line.used = 0;
    let mut step;
    let missing;
    step = line_append(line, label);
    match step {
        Ok(()) => {}
        Err(_) => return step,
    }
    step = line_append(line, COLON);
    match step {
        Ok(()) => {}
        Err(_) => return step,
    }
    match number {
        NumberFact::Known(value) => {
    step = line_decimal(line, value);
    match step {
        Ok(()) => {}
        Err(_) => return step,
    }
        }
        NumberFact::Unavailable => {
            missing = map_missing(MissingFact::Unavailable);
    step = line_append(line, missing);
    match step {
        Ok(()) => {}
        Err(_) => return step,
    }
        }
        NumberFact::NotApplicable => {
            missing = map_missing(MissingFact::NotApplicable);
    step = line_append(line, missing);
    match step {
        Ok(()) => {}
        Err(_) => return step,
    }
        }
    }
    step = line_append(line, LF);
    match step {
        Ok(()) => {}
        Err(_) => return step,
    }
    Ok(())
}

/// 原Error阶段Some优先；仅None时消费缺失解释，不修改原Error。
pub(crate) fn line_stage(line: &mut Line, label: &[u8], facts: &ErrorFacts, simple: bool) -> Result<(), F> {
    let stage = facts.error.stage;
    let text;
    let code;
    let missing;
    let step;
    match stage {
        Some(stage) => {
            text = map_error_stage(stage);
            code = Some(stage as u64);
            step = line_enum(line, label, text, simple, code);
        }
        None => {
            missing = map_missing(facts.stage_if_absent);
            step = line_text(line, label, missing);
        }
    }
    step
}

/// 写入完整有符号十进制，涵盖 i64::MIN，不执行有符号求负。
pub(crate) fn line_signed_number(line: &mut Line, label: &[u8], value: i64) -> Result<(), F> {
    line.used = 0;
    line_append(line, label)?;
    line_append(line, COLON)?;
    append_signed_decimal(line, value)?;
    line_append(line, LF)
}

fn append_signed_decimal(line: &mut Line, value: i64) -> Result<(), F> {
    let magnitude = if value < 0 {
        line_append(line, MINUS)?;
        (-(value as i128)) as u64
    } else {
        value as u64
    };
    line_decimal(line, magnitude)
}

/// 原Error索引Some优先，保持精确u64和原始输入域含义。
pub(crate) fn line_index(line: &mut Line, label: &[u8], facts: &ErrorFacts) -> Result<(), F> {
    let index = facts.error.input_index;
    let number = match index {
        Some(value) => NumberFact::Known(value),
        None => match facts.index_if_absent {
            MissingFact::Unavailable => NumberFact::Unavailable,
            MissingFact::NotApplicable => NumberFact::NotApplicable,
        },
    };
    let step = line_number(line, label, number);
    step
}

/// 观察位置独立于原输入索引；仅有载荷的分支附上从0起的精确位置。
pub(crate) fn line_position(line: &mut Line, position: &Position, simple: bool) -> Result<(), F> {
    let text = map_position(position);
    let code = None;
    let mut step;
    line.used = 0;
    step = line_append(line, LABEL_POSITION);
    match step {
        Ok(()) => {}
        Err(_) => return step,
    }
    step = line_append(line, COLON);
    match step {
        Ok(()) => {}
        Err(_) => return step,
    }
    step = append_enum_value(line, text, simple, code);
    match step {
        Ok(()) => {}
        Err(_) => return step,
    }
    match position {
        Position::GraphVertex(index) | Position::GraphEdge(index) | Position::OriginalOccurrence(index)
        | Position::TreeNode(index) | Position::NumericLimb(index) | Position::ResultIndex(index) => {
            let value = *index;
    step = line_append(line, POSITION_SUFFIX);
    match step {
        Ok(()) => {}
        Err(_) => return step,
    }
    step = line_decimal(line, value);
    match step {
        Ok(()) => {}
        Err(_) => return step,
    }
        }
        Position::SignedResultIndex(index) => {
            line_append(line, POSITION_SUFFIX)?;
            append_signed_decimal(line, *index)?;
        }
        Position::Unavailable | Position::NotApplicable => {}
    }
    step = line_append(line, LF);
    match step {
        Ok(()) => {}
        Err(_) => return step,
    }
    Ok(())
}
