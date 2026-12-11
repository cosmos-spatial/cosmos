# COSMOS C ABI v1

把 `cosmos.h` 加入头文件搜索路径，链接 `cosmos.dll.lib`，运行时把 `cosmos.dll` 放在可执行文件旁。产物目标为 Windows x64 / MSVC。编译以下示例使用 `cl /std:c11 /utf-8 example.c cosmos.dll.lib`。

`cosmos_v1_rational_calc` 接收并交付规范有理值，分子和分母各至多 20 个低位在前的 32 位字。四则在固定栈暂存上完成，其中每个中间结果及四则暂存槽各 41 字。输入可在同一次调用中重复，输出须分离。调用不占上下文槽，结果超出 20 字或发生除零时保留调用方原有输出。

`cosmos_v1_from_curves` 从已给定的解析载体和有理端点发布开闭线支撑或严格定向区域。端点仍须落在每轴 ±1 m 内。载体系数（包括解析弧心）按有理容量、精确相容性和拓扑前件核验。原 `cosmos_v1_region_exact`、`cosmos_v1_wire_exact` 的圆心物理范围仍为每轴 ±1 m。

```c
#include "cosmos.h"

int main(void) {
    cosmos_context *ctx;
    cosmos_handle a, b, result;
    if (cosmos_v1_open(&ctx) != COSMOS_OK) return 1;

    if (cosmos_v1_rectangle(ctx, (cosmos_point){0, 0}, (cosmos_point){10, 10}, &a) ||
        cosmos_v1_rectangle(ctx, (cosmos_point){5, 0}, (cosmos_point){15, 10}, &b) ||
        cosmos_v1_union(ctx, a, b, &result) ||
        cosmos_v1_release(ctx, result)) {
        cosmos_v1_close(ctx);
        return 1;
    }
    return cosmos_v1_close(ctx) != COSMOS_OK;
}
```

坐标和距离以纳米为单位。`point_set`、`point_set64`、`region` 和 `wire` 接受整数。`region_exact` 和 `wire_exact` 接受以 32 位小端字保存的有理载体及端点。严格造面的轮廓按顺序闭合，材料在左。`fill` 支持奇偶和非零绕数规则。

平台可以用 `rational_calc` 计算规范有理数，再用 `from_curves` 提交已恢复的解析载体。此入口检查每轴 ±1 m 的端点，圆心按精确载体系数核验。`region_exact` 和 `wire_exact` 对直接提交的圆心也执行 ±1 m 检查。

`union`、`intersection`、`difference`、`xor` 按操作数支持域执行精确运算。`buffer` 和 `buffer_diameter` 支持点集与线集，直径为奇数时仍保留半纳米半径。`offset` 和 `inset` 返回可继续参与布尔和净距的代数区域。`as_region` 返回 `0` 表示当前边界无法无损转换为普通区域。

净距输出 `0` 句柄表示存在空操作数。接触时获得可与阈值 0 精确比较的有效距离句柄。网格采用显式纳米原点及格距，输出整格号，圆弧和端点量化标记见头文件。

| 需要读取的内容 | 调用入口 |
|---|---|
| 几何种类、最高维和记录数 | `shape` |
| 精确顶点、解析边及系数 | `exact_point`、`exact_edge`、`scalar_info`、`scalar_words` |
| 普通交和完整内缩的各维结果 | `intersection_all`、`inset_all`、`take_parts` |
| 精确净距、选择端点和有序点对 | `distance`、`distance_between`、`compare_distance`、`distance_pair`、`distance_node` |
| 可再次作为点输入的普通最近点对 | `distance_ordinary`、`ordinary_pair` |
| 直接圆盘外扩的资格和源根量测 | `offset_radius`、`offset_distance`、`offset_pair` |
| 关系、点定位和全部最近见证 | `intersection_dimension`、`contour_relation`、`locate_batch`、`nearest` |
| 多输入区域运算与变换 | `boolean_many`、`region_chain`、`transform` |
| 精确投影与有证面积、长度 | `project`、`measure` |
| 精确游走与分量 | `walk_info`、`walk_edges`、`component_info`、`component_members` |
| 线网、组面与分割 | `network`、`face`、`polygonize`、`split`、`part` |
| 圆盘和圆端直段批量 | `disk_union`、`disk_contacts`、`compare_round`、`round_clearances` |
| 三角网、集合和及凸专用运算 | `delaunay`、`constrained_delaunay`、`minkowski`、`convex_offset`、`convex_inset` |
| 平台显示 | `display_edges`、`display_pair` |
| 平台网格、来源及同格点索引 | `export_grid`、`grid_info`、`grid_rows`、`grid_points_at` |

使用 `scalar_info` 确认表示，再用 `scalar_words` 读取每项分数的全部位。标量定位符随原对象失效。`take_parts` 成功后原报告失效，新句柄各自持有对应维度的结果。显示和网格供平台消费，精确句柄仍可用于后续计算。

每个上下文独占 4,096 个槽，同一线程串行操作。对象可提前释放，关闭回收同一上下文内所有在用对象。跨上下文、过期和类别错误的句柄返回 `COSMOS_BAD_HANDLE`。`COSMOS_LIMIT` 表示输入、表示或目录容量已达上限，`COSMOS_BUDGET` 表示受控工作集不足，`COSMOS_ALLOCATION_FAILED` 表示平台实际分配失败。非成功时输出保持原值。输入内存须满足头文件的有效范围、对齐和借用合同。

用 `cancel_open` 创建可选取消源，再用 `set_cancel` 绑定到上下文。其他线程可用 `cancel_request` 请求停止，也可将同一源显式绑定到多个独立上下文。已绑定引用可在 `cancel_close` 关闭源后继续存活。计算观察到取消时返回 `COSMOS_CANCELLED` 并保留原输出。已发布结果仍可读取、移交和释放。产生独立区域的 `face` 和 `part` 是可取消的计算。

圆端批量净距采用直中心段。约束三角化和 Minkowski 集合和采用含严格内孔的简单直边区域。线弧布尔、关系和净距使用其各自的解析几何合同。

Bridge 以申请容量和控制对象计量，使用 Windows 上 Rust `System` 的成对申请与释放。16 GiB 工作集计入同一上下文仍活的 Bridge 目录、载荷以及本次输入、转换、内核暂存和结果。同一物理载荷被多个句柄共享时计一次，最后一个持有者释放后归还额度。输入 C 数组计入实际借用范围。支持的运行环境为通常的 Windows x64 进程线程栈。

在项目根目录运行 `scripts/bridge/verify.ps1` 可生成 Debug 与 Release 产物，运行独立 C11 消费者并校验导出表。当前已验收版本交付 106 个 v1 符号。分发时配套复制完整的 [include 目录](../../include/cosmos)、导入库及 DLL。应用从 `cosmos.h` 引入公开声明。产物与原始命令日志保存在 `out/bridge/verify`。
