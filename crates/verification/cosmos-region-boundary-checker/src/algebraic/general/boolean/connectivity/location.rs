/// 点相对于当前已发布材料和连通查询的精确归属。
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum RegionComponentLocation<'a> {
    /// 位于开材料之内。两个编号从 0 开始。
    Interior { interior:usize, closed:usize },
    /// 无界外部为 0，有界孔从 1 开始。
    Complement { complement:usize },
    /// 点落在真实边界。所有命中原边按边号递增，仅保留一次。
    Boundary { closed:usize, pieces:&'a [u32] },
}
