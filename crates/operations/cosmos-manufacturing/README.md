# 显式制造格

本 crate 提供输出转换所需的独立数值原语。调用方给定一维制造格的精确有理原点、严格正格距和 `i64` 闭索引域，可以在一维轴上查询规范有理或二次坐标。`locate_grid_coordinate` 返回可编码域外、恰格或包含该坐标的相邻格号，并精确比较半格。返回位置供具体制造转换自行决定策略。

各向同性格上的固定弦约束支持 `i64` 位移和完整 `i64` 格号端点对。`relative_lattice_circle_centers` 和 `relative_lattice_circle_centers_from_endpoints` 返回 `i128` 的相对基点和本原步向，覆盖全部格点解。端点入口先拓宽后作差，允许位移超出 `i64`。轴奇偶不同时无解。零位移由具名合同拒绝，由具体整圆入口定义其圆心参数。

依赖只指向 `cosmos-foundation`、`cosmos-memory`、`cosmos-numeric`。结果不携带 Region 或制造记录发布权限。格号查询由调用方提供初始化幅值暂存，固定弦计算使用固定宽度整型。两条路径都无动态申请。
