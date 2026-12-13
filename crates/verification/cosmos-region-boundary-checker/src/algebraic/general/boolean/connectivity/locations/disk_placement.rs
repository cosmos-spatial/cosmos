/// 一个圆盘相对已发布正则闭材料的位置。圆周与边界可以有正长的共同弧。
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum DiskPlacement {
    /// 直径为零，圆盘材料为空。
    Empty,
    /// 整个闭盘都在材料的开内部。
    StrictlyInside,
    /// 材料包覆整盘，圆周与材料边界有公共点，含全圆重合。
    CoveredWithContact,
    /// 盘内部同时含材料的内点和外点，不要求圆周穿过材料边界。
    Straddles,
    /// 闭盘与材料相交但没有共同内点，含与孔壁全圆重合。
    Touches,
    /// 正直径闭盘与材料无公共点。
    Disjoint,
}
