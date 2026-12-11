use super::Cut;

/// 已建立有限投影及面积候选。交点证书仍借同一真实线域逐项核验。
#[derive(Clone, Copy)]
pub enum Projection {
    Empty { maximum: Option<Cut> },
    Closed { start: Cut, end: Cut, area: bool },
}
