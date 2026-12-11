/// 几何事件对每个原始出现独立保留其遍历端点或内部身份。
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum PointPosition {
    Start,
    End,
    #[default]
    Interior,
}
