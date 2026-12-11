/// 读取宿主的精确验证结果，非生产凭据或公开树枚举。
#[derive(Debug, PartialEq, Eq)]
pub enum ReadProbe {
    Leaf { key: u64 },
    Branch { left: usize, right: usize },
}
