/// 局部环序派生的独占初始化存储；使用前缀由同批容量计划确定。
/// 成功结果借顶点行边界、出边和后继。数值工作区只在派生调用期间占用。
pub struct ArrangementRotationStorage<'s, 'w> {
    pub vertex_offsets: &'s mut [usize],
    pub outgoing: &'s mut [usize],
    pub left_next: &'s mut [usize],
    pub workspace: &'w mut [u32],
}
