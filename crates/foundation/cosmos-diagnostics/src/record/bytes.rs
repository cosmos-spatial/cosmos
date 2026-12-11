//! 所有读写均受检；未发布部分可以改写，逻辑长度只在完整复制后提交。

use crate::FormationFailure as F;

/// 读取已初始化的单字节；越界返回存储不变量失败，不触发索引 panic。
/// 时间和额外空间 O(1)，借用仅在本次调用存活。
pub(crate) fn read_byte(bytes: &[u8], index: usize) -> Result<u8, F> {
    let slot = bytes.get(index);
    match slot {
        Some(&value) => Ok(value),
        None => Err(F::StorageInvariant),
    }
}

/// 写入实际范围内的单字节；错误时不访问范围外存储，时间/空间 O(1)。
pub(crate) fn write_byte(bytes: &mut [u8], index: usize, value: u8) -> Result<(), F> {
    let view = &mut *bytes;
    let selected = view.get_mut(index);
    match selected {
        Some(slot) => {
            *slot = value;
            Ok(())
        }
        None => Err(F::StorageInvariant),
    }
}

/// 受检复制完整文本，只有复制全部成功才提交 used。
///
/// 入口必须保持 used <= limit <= output.len()，违背时分类返回。
/// 结束位置受检，不把容量/算术错误交给 panic。循环 index < text_len 且
/// base + index < end <= limit，普通递增因此可表示；失败残留不能输出。
/// 时间 O(n)，n 为 text 字节数；额外空间 O(1)，无共享可变状态。
pub(crate) fn append_bytes(output: &mut [u8], used: &mut usize, limit: usize, text: &[u8]) -> Result<(), F> {
    let output_len = output.len();
    let text_len = text.len();
    let base = *used;
    let invalid = base > limit || limit > output_len;
    if invalid {
        return Err(F::StorageInvariant);
    }
    let checked = base.checked_add(text_len);
    let end = match checked {
        Some(end) => end,
        None => return Err(F::ArithmeticCapacity),
    };
    let exceeds = end > limit;
    if exceeds {
        return Err(F::RequiredCapacity);
    }
    let mut index = 0;
    let mut in_range;
    let mut destination;
    let mut read;
    let mut value;
    let mut write;
    loop {
        in_range = index < text_len;
        if !in_range { break; }
        destination = base + index;
        read = read_byte(text, index);
        value = match read {
            Ok(value) => value,
            Err(error) => return Err(error),
        };
        write = write_byte(&mut *output, destination, value);
        match write {
            Ok(()) => {}
            Err(_) => return write,
        }
        index += 1;
    }
    *used = end;
    Ok(())
}

/// 复用完整行暂存；上限恒为数组实际128字节，时间 O(n)、额外空间 O(1)。
pub(crate) fn line_append(line: &mut super::storage::Line, text: &[u8]) -> Result<(), F> {
    let bytes: &mut [u8] = &mut line.bytes;
    let used = &mut line.used;
    let step = append_bytes(bytes, used, 128, text);
    step
}
