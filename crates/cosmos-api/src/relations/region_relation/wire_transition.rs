/// 原轮廓在接点两侧开部的材料关系。接触允许折返、尖点和重走。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WireSourceTransition {
    /// 开放轮廓的起点，没有入行。
    Start,
    /// 开放轮廓的终点，没有出行。
    End,
    /// 接点位于同一开分量之内，未接触真边界。
    Continue,
    /// 补集到开内部，包含从孔进入材料。
    Enter,
    /// 开内部到补集，包含从材料进入孔。
    Exit,
    /// 从非边界进入共边行。
    BeginBoundary,
    /// 两侧都沿边，允许换边或反向重走。
    FollowBoundary,
    /// 离开共边行进入开内部或补集。
    EndBoundary,
    /// 在真边界处接续同一个开内部。
    InteriorContact,
    /// 在真边界处从一个开内部转入另一个开内部。
    InteriorChange,
    /// 在真边界处接续同一个补集分量。
    ComplementContact,
    /// 在真边界处从一个补集分量转入另一个补集分量。
    ComplementChange,
}
