use super::{
    super::{ArrangementFaces, capacity::overflow},
    MaterialMember,
};
use cosmos_foundation::Result;
use core::alloc::Layout;

/// 选定输入所需的控制槽容量，取本批实际原子边数和真实面数。
pub struct ArrangementMaterialCapacity {
    atoms: usize,
    faces: usize,
}

impl ArrangementMaterialCapacity {
    pub fn atom_slots(&self) -> usize {
        self.atoms
    }

    /// `members` 和 `queue` 各需此数目的槽，含无界面。
    pub fn face_slots(&self) -> usize {
        self.faces
    }
}

/// 调用方预备的独占初始化槽。成功结果只借贡献和成员前缀。
pub struct ArrangementMaterialStorage<'m, 'w> {
    pub atom_deltas: &'m mut [i8],
    pub members: &'m mut [Option<MaterialMember>],
    pub queue: &'w mut [usize],
}

/// 填充专用独占槽。绕数及成员各需一槽每面，临时贡献一槽每原子边、队列一槽每面。
pub struct ArrangementWindingStorage<'m, 'w> {
    pub windings: &'m mut [Option<i64>],
    pub members: &'m mut [Option<MaterialMember>],
    pub atom_deltas: &'w mut [i64],
    pub queue: &'w mut [usize],
}

impl ArrangementFaces<'_, '_, '_, '_, '_> {
    /// @brief 按本批已形成的实际数量规划任一输入的材料判定存储。
    /// @return 布局溢出返回 `RepresentationCapacityExceeded`。调用方计量同时活跃的输入、
    /// 结果、控制槽及对齐。规划不申请、不读取轮廓归属，O(1)。
    pub fn material_capacity(&self) -> Result<ArrangementMaterialCapacity> {
        let atoms = self.components().rotation().events().edge_count();
        let faces = self.face_count();
        Layout::array::<i8>(atoms).map_err(|_| overflow())?;
        Layout::array::<Option<MaterialMember>>(faces).map_err(|_| overflow())?;
        Layout::array::<usize>(faces).map_err(|_| overflow())?;
        Ok(ArrangementMaterialCapacity { atoms, faces })
    }
}
