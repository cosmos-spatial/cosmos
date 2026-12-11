/// 可取得时记录故障所属阶段；数值用于诊断，不承诺稳定 ABI。
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum ErrorStage {
    /// 输入与合同核验。
    InputValidation = 1,
    /// 资源准入。
    ResourceAdmission = 2,
    /// 私有候选构造。
    CandidateConstruction = 3,
    /// 候选独立检查。
    CandidateValidation = 4,
    /// 完整结果提交。
    Commit = 5,
}
