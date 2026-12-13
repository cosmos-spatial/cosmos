/// 在同一次连通查询中选面。列表内的重复编号只计一次，孔号从 1 开始。
#[derive(Clone,Copy)]
pub enum RegionSelection<'a> {
    /// 取给定内部分量闭包的并。只共享点的内部分量可分别选取。
    Interiors(&'a [usize]),
    /// 取给定闭材料分量的并，保留单点相接的全部材料。
    Closed(&'a [usize]),
    /// 取所列孔的闭包。孔中的材料岛仍被排除在开部之外。
    Holes(&'a [usize]),
    /// 保留原材料并填入所列孔。
    FillHoles(&'a [usize]),
    /// 保留原材料并填入一切有界补集分量。
    FillAllHoles,
}
