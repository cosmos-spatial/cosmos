use super::ClipRational;

/// 资格扫描所需的精确源载体信息。
pub enum WindowCarrier {
    Segment { coefficients_fit: bool },
    Arc { circle: Option<[ClipRational; 3]>, counterclockwise: bool },
}
