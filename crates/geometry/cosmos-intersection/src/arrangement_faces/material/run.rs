use super::{
    super::{ArrangementFaces, storage::prefix},
    ArrangementMaterial, ArrangementMaterialStorage,
    propagation::propagate,
    selection::Selection,
    sources::collect_deltas,
};
use crate::overlap_preflight::observe;
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};

impl<'o, 's, 'a, 'n, 'd> ArrangementFaces<'o, 's, 'a, 'n, 'd> {
    /// @brief 按完整原轮廓归属，求一个输入在本批所有真实面上的材料成员。
    /// @param[in] contour_owners 按原轮廓顺序，每个轮廓提供一个输入编号。
    /// @param[in] input_count 声明输入数，输入编号范围为 `0..input_count`，允许无轮廓的输入。
    /// @param[in] input 选定输入编号。
    /// @param[in,out] storage 按 `material_capacity` 预备、完整初始化的独占槽。
    /// @param[in] cancel 取消令牌。
    /// @return 归属表形状或编号越界返回 `ContractMismatch`；重复覆盖或不能一致取 0/1 的
    /// 候选返回 `CandidateRejected`。短槽、容量错误和取消各按原类别退出。
    /// @post 无界面为 0，每条开边满足左右成员差等于选定输入的来源贡献。
    /// @note 原子边二价细分保持方向和全部来源，按原子边核覆盖，按子边核两侧面。
    /// 轮廓开闭标志表达原始邻接，完整材料边界可由多个开放源轮廓组成。
    /// 沿用本批准确的解析线弧及拓扑，本步骤仅用整数求解成员方程。
    /// @complexity 每输入时间 O(C+A+J+E+F)，C 为原轮廓数，A 为原子边数，J 为原始覆盖
    /// 出现数，E 为细分子边数，F 为面数。调用方预备 O(A+F) 槽，无存储申请。
    /// @thread_safety 无共享写状态。成功视图借同批面、完整归属及贡献和成员前缀，队列可
    /// 立即复用。失败无结果，即使槽已部分写入也可直接再次独占借用。
    pub fn material_for_input<'m>(
        &'m self,
        contour_owners: &'m [usize],
        input_count: usize,
        input: usize,
        storage: ArrangementMaterialStorage<'m, '_>,
        cancel: CancellationToken<'_>,
    ) -> Result<ArrangementMaterial<'m, 'o, 's, 'a, 'n, 'd>> {
        observe(cancel)?;
        let events = self.components().rotation().events();
        if contour_owners.len() != events.original_contours().len() || input >= input_count {
            return Err(Error::new(ErrorCode::ContractMismatch));
        }
        for &owner in contour_owners {
            observe(cancel)?;
            if owner >= input_count {
                return Err(Error::new(ErrorCode::ContractMismatch));
            }
        }
        let capacity = self.material_capacity()?;
        let atom_deltas = prefix(storage.atom_deltas, capacity.atom_slots())?;
        let members = prefix(storage.members, capacity.face_slots())?;
        let queue = prefix(storage.queue, capacity.face_slots())?;
        collect_deltas(events, contour_owners, input, atom_deltas, cancel)?;
        propagate(self, atom_deltas, members, queue, cancel)?;
        observe(cancel)?;
        Ok(ArrangementMaterial {
            faces: self,
            contour_owners,
            input_count,
            selection: Selection::Input { index: input, atom_deltas },
            members,
        })
    }
}
