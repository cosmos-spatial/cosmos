use cosmos_foundation::{Error, ErrorCode, ErrorStage, Result};
use cosmos_pointset::Point;
use cosmos_support_checker::{DirectedFragment, validate_directed_fragment};

/// 单个目标的闭支撑。按一个原始位置参与净距比较，圆周没有内部材料或人为接缝。
#[derive(Clone, Copy)]
pub enum ClearanceSupport {
    /// 单个整纳米点。
    Point(Point),
    /// 一个非退化闭直段或有向圆弧。
    Fragment(DirectedFragment),
    /// 经过 through 的整圆圆周。圆心与圆上点须相异，半径不要求为整数。
    Circle { center: Point, through: Point },
}

impl ClearanceSupport {
    /// P0 点已经校验窗口。整圆只要求给定的圆心和圆上点在窗内。
    pub fn validate(self) -> Result<()> {
        match self {
            Self::Point(_) => Ok(()),
            Self::Fragment(fragment) => validate_directed_fragment(fragment),
            Self::Circle { center, through } if center == through => Err(Error {
                code: ErrorCode::ContractMismatch,
                stage: Some(ErrorStage::InputValidation), input_index: None,
            }),
            Self::Circle { .. } => Ok(()),
        }
    }
}
