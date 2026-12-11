/// 两种全圆锚点或具体相邻圆对的交点。编号只在本次准备中解释。
#[derive(Clone,Copy,Eq,PartialEq)]
pub(in crate::algebraic::general::point_buffer) enum End {
    West,
    East,
    Lower(usize),
    Upper(usize),
}
