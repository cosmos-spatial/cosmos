use cosmos_intersection::RationalInputLimbs;

/// 正向或反向的有理相似。方向决定矩阵第二列，并由发布路径据此处理材料侧。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SimilarityOrientation {
    Preserving,
    Reversing,
}

/// 借用的精确变换描述。矩阵为 ((a,−εb),(b,εa))，ε 由旋向决定。
/// 两个参数入口描述同一数学对象。用幅值传参时，分子及正分母按小端 u32 字，
/// 采用无前导零、互素的规范表示。零写作空分子及分母 [1]。
#[derive(Clone, Copy)]
pub struct RegionSimilarity<'a> {
    pub(super) values: ParameterValues<'a>,
    pub(super) orientation: SimilarityOrientation,
}

#[derive(Clone, Copy)]
pub(super) enum ParameterValues<'a> {
    Integers([i64; 4]),
    Limbs([RationalInputLimbs<'a>; 4]),
}

impl<'a> RegionSimilarity<'a> {
    /// 给定首列及平移，按 a、b、tx、ty 的次序提交任意有限位长的规范有理分量。
    /// 本构造只借用描述。执行变换时检验编码、既约性和首列非零，非法参数返回
    /// ContractMismatch。幅值的实际借用和检验暂存进入该调用预算。
    pub const fn from_limbs(
        column: [RationalInputLimbs<'a>; 2], translation: [RationalInputLimbs<'a>; 2],
        orientation: SimilarityOrientation,
    ) -> Self {
        Self { values: ParameterValues::Limbs([column[0], column[1], translation[0], translation[1]]), orientation }
    }

    /// 两个线性分量及两轴平移均用整值给定。执行时检查首列非零。
    pub const fn from_integers(column: [i64; 2], translation: [i64; 2], orientation: SimilarityOrientation) -> Self {
        Self { values: ParameterValues::Integers([column[0], column[1], translation[0], translation[1]]), orientation }
    }

    /// 整纳米平移，线性部分为单位矩阵。
    pub const fn translation(dx: i64, dy: i64) -> Self {
        Self::from_integers([1, 0], [dx, dy], SimilarityOrientation::Preserving)
    }
}
