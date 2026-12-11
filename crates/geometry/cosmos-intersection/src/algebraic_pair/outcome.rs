use cosmos_numeric::RadicalExpression;

/// 同一局部根基内的载体系数行。所有行只在当前独占数值区中解释。
#[derive(Clone, Copy)]
pub enum AlgebraicCarrier {
    /// ax+by=c。
    Line([usize; 3]),
    /// (x−h)²+(y−k)²=ρ。
    Circle([usize; 3]),
}

/// 同一根基内的坐标 (A+B√Δ)/D。D 的真值严格正，Δ 非负。
#[derive(Clone, Copy)]
pub struct AlgebraicCoordinateFormula {
    pub numerator: RadicalExpression,
    pub denominator: usize,
}

/// 两轴以相同 Δ 及真实分支构造。两坐标各以纳米计。
#[derive(Clone, Copy)]
pub struct AlgebraicPointFormula(pub [AlgebraicCoordinateFormula; 2]);

/// 两个载体的完整实交。重合载体的有限片段仍需精确区间比较。
pub enum AlgebraicPair {
    Empty,
    Coincident,
    One(AlgebraicPointFormula),
    Two([AlgebraicPointFormula; 2]),
}
