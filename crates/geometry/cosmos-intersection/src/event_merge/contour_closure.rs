/// 轮廓是否具有末片段到首片段的真实邻接。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ContourClosure {
    Open,
    Closed,
}
