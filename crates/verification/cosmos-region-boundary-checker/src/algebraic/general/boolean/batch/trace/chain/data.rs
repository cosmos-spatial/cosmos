use super::{AlgebraicBoundaryPieceView, Operation, PublishedAlgebraicRegion, Storage};

/// 有序求值中把累计成员强制写成固定值的输入。并入真写真，交假或减真写假。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RegionChainWrite {
    /// 位置零为并入种子，其余位置减一即指令切片下标。
    pub input: u32,
    pub operation: Operation,
}

/// 有向子段一侧的真实开面求值。无强制写入时，从初始的假开始解释。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RegionChainSide {
    /// 该侧被多少输入位置覆盖，含种子，重复引用逐位置计。
    pub depth: u32,
    /// 最后一次不依赖前值的强制赋值，可来自不与本段共边的掩模。
    pub last_write: Option<RegionChainWrite>,
    /// 其后有效异或的次数为奇数。无强制写入时按全链统计。
    pub inverted: bool,
}

/// 在这段实际成品边上贡献同一正长支撑的输入边。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RegionChainSource {
    pub input: u32,
    pub operation: Operation,
    /// 原始普通区域或代数区域的局部规范边号。
    pub edge: u32,
    /// 原边方向相反时，输入材料在成品有向边的右侧。
    pub reversed: bool,
}

/// 按最终材料在左的方向借读子段。端点接触不计入来源。
pub struct RegionChainSpan<'a> {
    pub geometry: AlgebraicBoundaryPieceView<'a>,
    pub left: RegionChainSide,
    pub right: RegionChainSide,
    labels: &'a [u32],
}

pub(in super::super) fn operation(code: u32) -> Option<Operation> {
    match code {
        1 => Some(Operation::Union),
        2 => Some(Operation::Intersection),
        3 => Some(Operation::Difference),
        4 => Some(Operation::SymmetricDifference),
        _ => None,
    }
}

impl RegionChainSpan<'_> {
    pub fn source_count(&self) -> usize { self.labels.len() / 3 }

    /// 原序位置严格递增。只读借用并按号访问，越界返回 None。
    pub fn source(&self, index: usize) -> Option<RegionChainSource> {
        let start = index.checked_mul(3)?;
        let &[input, edge, flags] = self.labels.get(start..start.checked_add(3)?)? else { return None; };
        Some(RegionChainSource { input, edge, operation: operation(flags >> 1)?, reversed: flags & 1 != 0 })
    }
}

/// 零号留给没有强制赋值，非零为原位置加一。末次赋值后只会翻转或保持。
pub(in super::super) fn side(depth: u32, pos: u32, op: u32, final_bit: bool) -> Option<RegionChainSide> {
    let last_write = if pos == 0 {
        if op != 0 { return None; }
        None
    } else {
        let operation = operation(op)?;
        if operation == Operation::SymmetricDifference { return None; }
        Some(RegionChainWrite { input: pos - 1, operation })
    };
    let value = last_write.is_some_and(|w| w.operation == Operation::Union);
    Some(RegionChainSide { depth, last_write, inverted: value != final_bit })
}

/// 自持成品、来源目录和必要切点，全部经过同一次核验并移交。
pub struct PublishedMixedChainTrace(pub(super) Storage);

impl PublishedMixedChainTrace {
    pub fn region(&self) -> &PublishedAlgebraicRegion { &self.0.region }
    pub fn into_region(self) -> PublishedAlgebraicRegion { self.0.region }
    /// 只供同步登记。区域、目录与必要切点共八个物理范围，地址只在报告存活期间有效。
    pub fn borrowed_allocation_ranges(&self) -> cosmos_foundation::Result<[[usize; 2]; 8]> {
        self.0.borrowed_allocation_ranges()
    }

    pub fn span_count(&self, piece: usize) -> Option<usize> { self.0.span_count(piece) }

    pub fn span(&self, piece: usize, index: usize) -> Option<RegionChainSpan<'_>> {
        let (geometry, words) = self.0.span_data(piece, index)?;
        let &[l, r, a, op_a, b, op_b, ref labels @ ..] = words else { return None; };
        let left = side(l, a, op_a, true)?;
        let right = side(r, b, op_b, false)?;
        Some(RegionChainSpan { geometry, left, right, labels })
    }
}
