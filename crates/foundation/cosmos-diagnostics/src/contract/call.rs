/// 验证专用按值事件；只保存预给身份的相等结果，不保存收到的指针。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Call {
    Unused,
    Query,
    Get { slot: bool },
    Set { value: i32 },
    Iob { index: u32 },
    Lock { same: bool },
    Write { same: bool, buffer: bool, size: usize, count: usize },
    Flush { same: bool },
    Unlock { same: bool },
}
