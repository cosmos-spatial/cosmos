/// 查询的距离定义。闭材料使用点定位判定零距，真实边界由原边几何认证零距。
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Target {
    Material,
    Boundary,
}
