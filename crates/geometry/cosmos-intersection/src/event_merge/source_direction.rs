/// 源遍历相对参考正向。直线用字典序，圆用逆时针周序。
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SourceDirection {
    #[default]
    Forward,
    Reverse,
}
