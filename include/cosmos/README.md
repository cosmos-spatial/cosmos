# COSMOS C SDK v1

适用于 Windows x64 / MSVC。分发目录提供 C 头文件、`lib/cosmos.dll.lib` 和 `bin/cosmos.dll`。长度单位默认为纳米。

在分发包根目录打开 x64 MSVC 开发者 PowerShell，运行下列命令可检查轮廓开闭和材料接点。示例源码和共用头文件在 `examples/` 目录内。程序与 DLL 位于同一目录，无需修改系统搜索路径。

```powershell
cl.exe /nologo /std:c11 /utf-8 /Iinclude/cosmos examples/wire-junction.c lib/cosmos.dll.lib /Fe:bin/wire-junction.exe
if ($LASTEXITCODE -ne 0) { throw "编译失败" }
./bin/wire-junction.exe
if ($LASTEXITCODE -ne 0) { throw "运行失败" }
```

下面的内嵌示例使用 `<cosmos/cosmos.h>`，编译时将头文件搜索目录设为 `include`。独立示例通过 `"cosmos.h"` 引用同一套声明。

## 判断共边接触

下面的 C11 程序创建两个共享一条边的矩形，读取普通交的维度。维度为 `COSMOS_DIM_CURVE` 时，两个区域共边接触。

```c
#include <cosmos/cosmos.h>
#include <stdio.h>

int main(void) {
    cosmos_context *ctx = NULL;
    if (cosmos_v1_open(&ctx) != COSMOS_OK) {
        return 1;
    }

    cosmos_handle left = 0;
    cosmos_handle right = 0;
    cosmos_dimension dimension = COSMOS_DIM_EMPTY;
    cosmos_status status = cosmos_v1_rectangle(
        ctx, (cosmos_point){0, 0}, (cosmos_point){1000, 1000}, &left);
    if (status == COSMOS_OK) {
        status = cosmos_v1_rectangle(
            ctx, (cosmos_point){1000, 0}, (cosmos_point){2000, 1000}, &right);
    }
    if (status == COSMOS_OK) {
        status = cosmos_v1_intersection_dimension(ctx, left, right, &dimension);
        if (status == COSMOS_OK) {
            printf("Intersection dimension: %d\n", (int)dimension);
        }
    }

    cosmos_status closed = cosmos_v1_close(ctx);
    return status == COSMOS_OK && closed == COSMOS_OK && dimension == COSMOS_DIM_CURVE ? 0 : 1;
}
```

在 MSVC 开发者 PowerShell 中进入 SDK 目录，把示例保存为 `touch.c`，再编译并运行。预期输出为 `Intersection dimension: 1`。

```powershell
cl.exe /nologo /std:c11 /utf-8 /W4 /WX /Iinclude touch.c lib/cosmos.dll.lib /Fe:bin/touch.exe
if ($LASTEXITCODE -ne 0) { throw "编译失败 $LASTEXITCODE" }
& './bin/touch.exe'
if ($LASTEXITCODE -ne 0) { throw "示例失败 $LASTEXITCODE" }
```

上下文关闭时回收该上下文仍持有的对象。需要提前释放单个对象时，使用 `cosmos_v1_release`。各入口的输入域、返回值和寿命合同见随附头文件。

## 从共边普通交量取投影占用

两个矩形沿 x = 4000 nm 共边，公共部分从 y = 1000 nm 延伸到 y = 3000 nm。取锚点 (0, 0)、方向 (0, 2)。投影参数区间为 [500, 1500]，乘方向向量的模长 2 得到 2000 nm。

`frame` 依次描述锚点的 x、y 和方向的 x、y。每个有理数用三个字段给出符号、分子字数、分母字数。对应幅值在 `words` 中按分子、分母依次连续存放。前三个数为零，各自只占一个分母字 1，最后两个字表示 2/1。

```c
#include <cosmos/cosmos.h>
#include <stdio.h>

#define TRY(call) do { if ((call) != COSMOS_OK) return 1; } while (0)

/* 本例的两界恰好相同，按实际分母 2^bits 逐字核对 2000 nm。 */
static int is_2000(const uint32_t *p, uint32_t n, uint64_t bits) {
    const uint64_t k = bits / 32;
    const uint64_t v = UINT64_C(2000) << (bits % 32);
    if (n != k + ((v >> 32) ? 2u : 1u)) return 0;
    for (uint32_t i = 0; i < n; ++i) {
        uint32_t part = i < k ? 0u : (i == k ? (uint32_t)v : (uint32_t)(v >> 32));
        if (p[i] != part) return 0;
    }
    return 1;
}

static int run(cosmos_context *ctx) {
    cosmos_handle a, b, report, projection, length, parts[3];
    TRY(cosmos_v1_rectangle(ctx, (cosmos_point){0, 0}, (cosmos_point){4000, 3000}, &a));
    TRY(cosmos_v1_rectangle(ctx, (cosmos_point){4000, 1000}, (cosmos_point){7000, 5000}, &b));
    TRY(cosmos_v1_intersection_all(ctx, a, b, &report));
    TRY(cosmos_v1_release(ctx, a));
    TRY(cosmos_v1_release(ctx, b));

    const cosmos_rational frame[4] = {{0,0,1}, {0,0,1}, {0,0,1}, {1,1,1}};
    const uint32_t words[5] = {1, 1, 1, 2, 1};
    TRY(cosmos_v1_project(ctx, report, frame, words, 5, &projection));
    TRY(cosmos_v1_take_parts(ctx, report, parts));
    for (int i = 0; i < 3; ++i) TRY(cosmos_v1_release(ctx, parts[i]));

    cosmos_projection_info info;
    cosmos_projection_interval row;
    TRY(cosmos_v1_projection_info(ctx, projection, &info));
    if (info.count != 1) return 1;
    TRY(cosmos_v1_projection_interval(ctx, projection, 0, &row));
    if (row.is_point) return 1;
    TRY(cosmos_v1_measure(ctx, projection, 32, &length));
    TRY(cosmos_v1_release(ctx, projection));

    uint32_t out[16];
    cosmos_measure_interval bounds;
    TRY(cosmos_v1_measure_words(ctx, length, COSMOS_NANOMETRE, NULL, 0, &bounds));
    if ((uint64_t)bounds.lower_words + bounds.upper_words > 16) return 1;
    TRY(cosmos_v1_measure_words(ctx, length, COSMOS_NANOMETRE, out, 16, &bounds));
    if (bounds.unit != COSMOS_NANOMETRE || bounds.requested_width_bits != 32 ||
        !is_2000(out, bounds.lower_words, bounds.fraction_bits) ||
        !is_2000(out + bounds.lower_words, bounds.upper_words, bounds.fraction_bits)) return 1;
    TRY(cosmos_v1_release(ctx, length));
    puts("Projected length = 2000 nm");
    return 0;
}

int main(void) {
    cosmos_context *ctx;
    if (cosmos_v1_open(&ctx) != COSMOS_OK) return 1;
    int failed = run(ctx);
    cosmos_status closed = cosmos_v1_close(ctx);
    return failed || closed != COSMOS_OK;
}
```

将示例保存为 `occupied.c`，在 SDK 目录执行以下命令，预期输出为 `Projected length = 2000 nm`。

```powershell
cl.exe /nologo /std:c11 /utf-8 /W4 /WX /Iinclude occupied.c lib/cosmos.dll.lib /Fe:bin/occupied.exe
if ($LASTEXITCODE -ne 0) { throw "编译失败 $LASTEXITCODE" }
& './bin/occupied.exe'
if ($LASTEXITCODE -ne 0) { throw "示例失败 $LASTEXITCODE" }
```

- `project` 只借用普通交报告。示例可在投影后拆分报告，成功拆分后父句柄失效。区域普通交的三个分项均有句柄，即使对应分量为空。线集普通交缺省的二维项为 0，不能传给 `release`。
- 投影会合并相交或相接的参数区间。相同位置只计一次长度，间隙和独立单点不计长。单点与空投影都可以量得精确零，区分两者应读取区间数和 `is_point`。
- `measure` 返回自持结果。上下界为低字在前的非负分子，共同乘以 `2^-fraction_bits`。本例使用固定的 16 字缓冲并先检查容量。通用代码应按读取的字数之和受检分配，分别处理上下界，两者可以不同。

## 整批构造异宽圆端材料

将同一层的圆焊盘、直线走线、圆弧走线与整圆周按实际顺序填入 `cosmos_round_support` 数组，调用 `cosmos_v1_round_union`。每行按自己的 `diameter_nm` 加宽。所有点使用同一坐标系，每轴为 ±1,000,000,000 nm 内的整数。全部字段须初始化，未用字段可填零。

| kind | 必填点 | 支撑 |
|---|---|---|
| `COSMOS_ROUND_POINT` | start | 圆焊盘中心 |
| `COSMOS_SEGMENT` | start、end | 端点不同的闭直段 |
| `COSMOS_ARC_CCW`、`COSMOS_ARC_CW` | start、end、center | 端点不同、到圆心等距的逆时针或顺时针闭弧 |
| `COSMOS_ROUND_CIRCLE` | start、center | 以 center 为圆心、经过 start 的整圆周，两点须不同 |

直径为 5 nm 的焊盘半径为 2.5 nm。半径 5 nm 的整圆周按直径 4 nm 加宽得到内半径 3 nm、外半径 7 nm 的圆环。每行都要通过支撑检查，直径为零的行不贡献材料。此入口用点表示焊盘。旧接口 `compare_round` 和 `round_clearances` 仍允许零长中心段表示圆盘。

成功返回独立的 `COSMOS_KIND_ALGEBRAIC_REGION` 句柄，可立即复用输入数组。调用 `shape`、`exact_edge`、`locate` 或区域布尔入口读取和使用结果。即使所有直径均为零，返回的空区域也须调用 `release`。只含圆盘且需要普通区域时可用 `disk_union`。

### 从成品边界查回焊盘和走线

用 `cosmos_v1_trace_round_union` 提交相同的输入数组，成功得到一份 `COSMOS_KIND_ROUND_TRACE` 报告。区域、来源和切点由同一次合成产生，输入数组可立即复用。

1. 用 `shape` 取得规范边数 `edges`。片号 `piece` 从 0 开始。先调用 `round_trace_span(ctx, report, piece, 0, &row)`，得到这条边的子片数 `span_count`。空报告没有可读边。
2. 依次读出各子片。按材料在左的方向，`coordinates` 为起点和终点的 x、y。直段的 `carrier` 是 ax+by=c 的三个系数，圆弧的是圆心 x、y 与半径平方。用 `scalar_info` 和 `scalar_words` 读精确值。`walk` 与 `next` 分别表示所属游走、下一条规范边的编号。
3. 按 `source_count` 用 `round_trace_sources` 读取该子片的来源。来源号为原数组的零基下标，按升序给出。每批最多 `COSMOS_MAX_GRID_BATCH` 个，`first` 是在本子片来源列表中的起始位置。
4. 读完可直接 `release` 报告。若要继续量测或布尔，用 `take_round_region` 取走代数区域。需要一个空闲槽。成功后报告和借出的标量均失效，新区域单独释放。失败时原报告保持有效。已请求取消时仍可读取、移交和释放。

例如等宽走线的中心段从 x=0 到 10、从 x=4 到 14，均在同一水平线上。合成后沿 x 递增的直边有三个子片，来源依次为 `[0]`、`[0, 1]`、`[1]`。反向直边上的顺序相反。即使两条走线完全重合，也保留两个输入号。只在端点相切或完全被覆盖的图元不会成为该子片的来源。

## 检查孔盘和走线的包覆与间距

`cosmos_v1_round_boundary_gaps` 对每个输入项给出完整加宽形状在目标中的位置，以及它到目标全部真边界的最小间距。目标可以是普通或代数区域，量测包括孔壁和岛边。输入格式同 `round_union`，每一行单独计算，保持原序和重复项。输出和输入等长，不占句柄槽。

例如，若要检查一批孔盘相对钻前铜区的余量，可用 `COSMOS_ROUND_POINT` 给出圆心与孔径。下面的限值为示例参数，实际要求由应用指定。

```c
cosmos_round_support drills[] = {
    {{1000000, 1000000}, {0,0}, {0,0}, COSMOS_ROUND_POINT, 300000},
    {{2000000, 1000000}, {0,0}, {0,0}, COSMOS_ROUND_POINT, 300001}
};
cosmos_round_boundary_gap rows[2];
cosmos_status status = cosmos_v1_round_boundary_gaps(ctx, copper, drills, 2, 150000, rows);
```

仅在成功时读取 `rows`。先看 `placement`，再看 `gap_kind`。

- 严格内含时，间距是从完整孔盘向外到铜边的最小余量。分离时，间距是外侧间隙。覆盖接触、跨界和仅接触都给零间距，三者由位置码区分。孔盘开内部吞入整孔也属于跨界。
- `COSMOS_GAP_EXACT_NM` 表示恰为 `lower_nm`，`COSMOS_GAP_BETWEEN_NM` 表示严格落在它和下一个整数之间。`COSMOS_GAP_BEYOND_LIMIT` 表示严格超限。`COSMOS_GAP_NO_PAIR` 表示零径或目标为空。后两种的 `lower_nm` 均置零。
- 若要求孔盘严格内含且径向余量至少为正整数 L，可将上限设为 L，检查 `COSMOS_PLACEMENT_STRICTLY_INSIDE`，再接受严格超限或恰等于 L 的确值。若要求大于 L，只接受严格超限。

[完整 C11 示例](../../scripts/bridge/round-boundary-gaps.c)核对直槽中段靠近孔壁、圆周与弦的差别、奇数直径和满槽查询。

### 查出限距内的每条边

若要定位靠近孔盘或走线的具体边，调用 `cosmos_v1_trace_round_boundary`。报告独立持有本次查询的编号和命中表。目标和支撑数组可以释放。若还要按片号读边界坐标，请保留原目标。

1. 用 `round_boundary_summary` 读取输入项数和整纳米上限。用 `round_boundary_row` 读取第 i 项的整体分类和 `hit_count`。
2. 按行内位置调用 `round_boundary_hit`。每个原片在该行只出现一次，返回该片的最小间距、片号、两侧分量和 `enters_interior`。片号严格递增。零间距且进入位为 0 表示仅接触。若只关心相遇的原片，可将限值设为 0。
3. 同一报告可传给 `location_summary`、`location_piece`、`component_location`、`location_hits`。支撑 i 的首尾点号分别是 `2*i` 和 `2*i+1`。点和整圆周均重复 `start`，零径也保留两项。读取结束后调用 `release`。

例如直槽与矩形孔的底边相隔 1 nm，槽身跨过底边两端时，左右侧边的端点也在相同距离上。以 1 nm 为上限会列出三条原片。若多个间距只知处在同一开区间内，不能由片号或区间认定哪条最近。[完整 C11 示例](../../scripts/bridge/round-boundary-report.c)包含该直槽、相切圆周和端点查询。

## 两批走线和焊盘直接做布尔

例如把走线和焊盘填入左批，把需要去除的圆孔和槽填入右批。以下调用直接生成扣除右批后的铜区。

```c
cosmos_handle copper = 0;
cosmos_status status = cosmos_v1_round_boolean(
    ctx, COSMOS_DIFFERENCE, traces, trace_count, cuts, cut_count, &copper);
```

`traces` 与 `cuts` 都是按上表填写的 `cosmos_round_support` 数组。每侧先按材料并集解释，再在同一次排列中选面。右侧没有图元时可传 `NULL, 0`。两个数组可指向相同记录或部分重叠。检查顺序为先左后右，零直径也须合法。调用成功后可立即复用输入。读完应用 `cosmos_v1_release` 归还结果。

| 需要的结果 | 调用 |
|---|---|
| 全部覆盖、共同面积、左侧扣除右侧、仅一侧覆盖 | `round_boolean` 分别取 `COSMOS_UNION`、`COSMOS_INTERSECTION`、`COSMOS_DIFFERENCE`、`COSMOS_XOR` |
| 共同面积以外还要知道共边和孤点 | `cosmos_v1_round_intersection_all(ctx, traces, trace_count, cuts, cut_count, &report)` |

两种调用都只需一个结果槽。普通交按下节读取。参见[双批 C11 示例](../../scripts/bridge/round-batches.c)，其中共边在 y=1.5 nm，焊盘外切点在 x=21.5 nm。

### 查找成品边上的两批来源

若需要知道孔边来自哪些切除图元，调用 `cosmos_v1_trace_round_boolean`，参数同 `round_boolean`。切除批放在右侧，操作选 `COSMOS_DIFFERENCE`。返回的 `COSMOS_KIND_ROUND_BOOLEAN_TRACE` 报告同时持有成品和来源。

1. 用 `cosmos_v1_shape` 取得规范片数 `edges`。对每一片，先用 `cosmos_v1_round_boolean_span` 读第 0 行取得 `span_count`，再读其余行。行的方向、载体、端点和后继与单批追溯相同。
2. 按 `left_count`、`right_count` 分别用 `cosmos_v1_round_boolean_sources` 读两列，`side` 取 `COSMOS_ROUND_LEFT` 或 `COSMOS_ROUND_RIGHT`。每个原号从对应批的 0 开始。每批最多读取 `COSMOS_MAX_GRID_BATCH` 项，列内按升序排列。仅当这一批在子片一侧有材料、另一侧无材料时才列出来源。内部拼缝和只触到端点的图元不计入。
3. 对非空列，检查 `reverse_mask` 中的 `COSMOS_ROUND_LEFT_REVERSED` 或 `COSMOS_ROUND_RIGHT_REVERSED`。置位表示该输入批的材料在成品有向边的右方，未置位表示在左方。空列无方向，对应位为 0。
4. 读取后可直接释放报告，或用 `cosmos_v1_take_round_region` 移交同一次布尔的区域。成功移交后报告、来源和借出的标量一起失效。

例如从一块实心铜区扣除完全落在其内部的圆盘，成品孔边顺时针走，铜在左、被扣除的圆盘在右。孔边只列右批原号，右侧的反向标志为 1。调换一条直走线的起点和终点不会改变它所覆盖的材料，也不会改变反向位。参见[完整 C11 示例](../../scripts/bridge/round-boolean-trace.c)。

### 追溯共边和孤点的原始图元

使用 `cosmos_v1_trace_round_intersection`，参数同 `round_intersection_all`。返回的 `COSMOS_KIND_ROUND_INTERSECTION_TRACE` 报告保留整个普通交，并列出共同面积之外的接触来源。

| 读取项 | 含义 |
|---|---|
| `shape.dimension` 和 `walks` | 整个交集的最高维度及共同面积的边界游走数。纯面积交的维度是 2，空交是 −1 |
| `shape.edges` | 面外接触曲段数。用 `COSMOS_DIM_CURVE` 逐行读，每条曲段只列出覆盖整个开部的图元 |
| `shape.points` | 孤立接触点数。用 `COSMOS_DIM_POINT` 逐行读，每个点列出双方包含该点的所有图元 |

两个行号分别从 0 开始。用 `cosmos_v1_round_contact` 读取几何与左右列长。曲段的端点和载体与成品子片格式相同。孤点只读 `coordinates[0]`、`coordinates[1]`。用 `cosmos_v1_round_contact_sources` 读取所选维度和行号的左列或右列。每列按本批下标递增，同一输入出现只列一次。左右各取一个原号就是该处的一对来源。例如两条重复走线与对侧三条重复走线共边，报告保留两列共五个原号，对应六种配对。同一对图元可能出现在多行。

读取后可释放报告。还需整体求距时，先保留一个空槽，用 `cosmos_v1_take_round_intersection` 取得普通交。移交成功后原报告与其标量失效，新句柄可以作为 `COSMOS_OPERAND_SET`，也可按下节拆分。参见[接触与来源的 C11 示例](../../scripts/bridge/round-contact.c)。

## 按加工顺序扣槽与补铜

`cosmos_v1_mixed_region_chain` 从一块材料开始，按 `cosmos_region_step` 的数组顺序执行并、交、差或异或。种子和每个右操作数可分别取普通区域或代数区域。差集从当前材料扣掉该步的区域。重复出现的同一句柄每次都参与。交空后，下一步仍可以补回铜区。

例如在宽 40、高 20 的铜区上，沿 x = 20 切一条宽 9 的贯穿槽，再补回从 (18, 8) 到 (22, 12) 的矩形，点 (20, 10) 落在铜内。交换两步，该点就落在槽内。槽的两条直边始终位于 x = 15.5 和 x = 24.5，单位为纳米。

```c
const cosmos_region_step steps[] = {
    {cut,   COSMOS_DIFFERENCE, 0},
    {patch, COSMOS_UNION,      0}
};
cosmos_handle finished;
cosmos_status status = cosmos_v1_mixed_region_chain(ctx, board, steps, 2, &finished);
```

调用成功后 `finished` 为独立的代数区域，用毕调用 `cosmos_v1_release`。空链传入 `NULL, 0` 时保留种子几何。失败时输出不变，输入句柄继续有效。仅使用普通区域且需要普通区域结果时可用 `cosmos_v1_region_chain`。参见[完整 C11 示例](../../scripts/bridge/mixed-chain.c)。

### 查成品边的来源和两侧材料

`cosmos_v1_trace_mixed_region_chain` 与直接计算的输入相同，返回 `COSMOS_KIND_MIXED_CHAIN_TRACE` 报告。成品和追溯信息一起保留。即使原料句柄已经释放，仍可读取报告。

1. 从 `cosmos_v1_shape` 取得成品规范片数 `edges`。对每片用 `cosmos_v1_mixed_chain_span` 读取第 0 条子片，得到该片的 `span_count`，再按序读完。标量给出解析子片的端点和载体，`walk` 与 `next` 标识规范片的游走和后继。空成品没有子片。
2. 按 `source_count` 逐条调用 `cosmos_v1_mixed_chain_source`，得到同段原边、操作和方向。`input = 0` 表示种子，`input = i+1` 表示 `steps[i]`。`edge` 是该位置所用区域的规范片号。`reversed = 1` 表示该原边与成品边方向相反。仅在端点接触的边不列入。
3. 分别看 `left` 和 `right`。`depth` 计覆盖这一侧的输入位置数。`has_write` 为 1 时，`input` 和 `operation` 给出最后一次强制赋值。并入写真，交到区域之外或减去该处写假。没有赋值时从假开始。`inverted` 表示此后该侧有效异或次数为奇数。成品左侧最终为真，右侧为假。
4. 用 `cosmos_v1_take_mixed_region` 取得代数区域，需要一个空槽。成功后报告和旧标量失效。只查来源时可直接释放报告。

例如先与一个完全分离的窗口求交，再异或加入圆焊盘。圆边只来自焊盘，两侧最近一次强制写假却来自窗口。焊盘内侧发生一次反转，外侧保持假。[完整 C11 示例](../../scripts/bridge/mixed-trace.c)还展示了两侧覆盖层数相同的反向共边。

## 按覆盖层数选取材料

把同一坐标系下的普通区域或代数区域放入句柄数组，调用 `cosmos_v1_region_coverage`。每个数组位置独立计一层，同一个句柄放两次就贡献两层。沿共边相接或只碰一点不会产生新的重叠面积。选出的二维开面连同它们的边界一起交付为代数区域。

| 要保留的部分 | rule | threshold |
|---|---|---|
| 所有至少被两份材料覆盖的区域，含三重重叠 | `COSMOS_COVERAGE_AT_LEAST` | 2 |
| 只被两份材料覆盖的区域，排除三重重叠 | `COSMOS_COVERAGE_EXACTLY` | 2 |
| 被奇数份材料覆盖的区域 | `COSMOS_COVERAGE_ODD` | 0 |

前两种模式允许任意正阈值，超过输入位置数得到空区域。奇数模式将阈值填零。空族可传 `NULL, 0`。成功返回的句柄用毕调用 `cosmos_v1_release`。

```c
const cosmos_handle layers[] = {a, b, c};
cosmos_handle overlap;
cosmos_status status = cosmos_v1_region_coverage(
    ctx, layers, 3, COSMOS_COVERAGE_EXACTLY, 2, &overlap);
```

要解释成品边，改用同参的 `cosmos_v1_trace_region_coverage`。拿到 `COSMOS_KIND_COVERAGE_TRACE` 后可以释放原料。

- 用 `cosmos_v1_shape` 的 `edges` 遍历规范片。先用 `cosmos_v1_coverage_span` 读每片的第 0 条子片，取得 `span_count`，再读其余子片。沿成品方向，`left_depth` 满足选择规则，`right_depth` 不满足。选恰好两层时，右侧可能有三层。
- 按 `source_count` 调用 `cosmos_v1_coverage_source`。每行给出一个正长共段的输入位置和原边号。`reversed` 为 1 时原边与成品方向相反。穿过该边的材料可能同时增加两侧层数，只在一个点相交的边不计入来源。
- 调用 `cosmos_v1_take_coverage_region` 可用一个空槽接收成品，成功后原报告和标量失效。若只查层数及来源，直接释放报告即可。

[完整 C11 示例](../../scripts/bridge/coverage.c)演示三条带、相邻共边以及同一条成品边上的层数变化。

## 判断钻心落在哪个孔里

`cosmos_v1_locate_batch` 支持普通和代数区域，按点数组顺序写出内部、边界或外部。孔内和无界外部都返回 `COSMOS_EXTERIOR`。如果需要区分孔号，直接调用 `cosmos_v1_locate_components` 即可同时取得三态和分量，原区域与输入点随后都可释放。

1. 用 `cosmos_v1_location_summary` 读取点数、规范片数、开分量数、闭分量数和孔数。空点数组仍能查询分量和片。
2. 用 `cosmos_v1_component_location` 读取原序点。外部点的 `complement` 为 0 时在无界外部，为正时在相应的孔中。内部点给出 `interior` 和 `closed`。缺失的编号为 `COSMOS_ABSENT`。
3. 边界点给出 `closed` 和命中片数。按 `piece_count` 分批调用 `cosmos_v1_location_hits` 取全部片号，再用 `cosmos_v1_location_piece` 查每条片左邻的开材料与右邻的补集。两块铜只在一个角点相接时，该点属于一个闭分量，相邻边可分属两个开分量。
4. 所有编号仅在本报告内解释。用 `cosmos_v1_release` 释放报告。若还要读取边界坐标，请另行保留原区域。

[批量定位示例](../../scripts/bridge/component-locations.c)包括相切圆孔、点接触、重复点、部分读取和空点数组。

## 只填指定钻孔或提取所在铜区

`cosmos_v1_select_region_at_points` 接受原普通或代数区域、选取模式和同坐标系点数组。每次调用内部统一定位，不传其他报告的编号。重复命中同一分量只取一次。返回独立代数区域，含空结果均需 `cosmos_v1_release`。

| 模式 | 点的要求 | 返回材料 |
|---|---|---|
| `COSMOS_SELECT_INTERIORS` | 材料内部 | 取所在开分量的闭包。两铜岛只在一点相接时可分别取出 |
| `COSMOS_SELECT_CLOSED` | 材料内部或边界 | 取所在闭分量，保留仅点接触的相邻材料 |
| `COSMOS_SELECT_HOLES` | 有界孔内部 | 取所在孔的闭包，孔中岛的开内部仍排除 |
| `COSMOS_FILL_HOLES` | 有界孔内部 | 保留原材料并填入指定孔 |
| `COSMOS_FILL_ALL_HOLES` | 无点 | 填入全部有界补集分量 |

例如，`centers` 是过孔钻心数组，`count` 是数组长度。以下调用只填入钻心选中的孔。

```c
cosmos_handle filled;
cosmos_status status = cosmos_v1_select_region_at_points(
    ctx, board, COSMOS_FILL_HOLES, centers, count, &filled);
if (status == COSMOS_OK) {
    /* 在此使用 filled。board 仍可独立使用。 */
    status = cosmos_v1_release(ctx, filled);
}
```

若钻心落在无界外部、材料内部或孔壁上，指定填孔整批返回 `COSMOS_BAD_ARGUMENT`。可用 `locate_components` 检查各点归属。空提取给出空集，指定填孔的空批保持原集合。[完整 C11 示例](../../scripts/bridge/seed-selection.c)核对孔内岛和两相切圆孔。

## 区分铜区重叠、共边与点接触

两份区域可分别为普通区域或代数区域。只查闭交最高维时，用 `cosmos_v1_intersection_dimension`。需要区分包覆方式时，调用 `cosmos_v1_relate_regions`。结果直接写入调用方的一份结构，使用后无需释放。

```c
cosmos_region_relation r;
cosmos_status status = cosmos_v1_relate_regions(ctx, copper, pad, &r);
if (status == COSMOS_OK && r.covers && !r.contains_in_interior && r.intersects) {
    /* 焊盘在铜区内且与铜区边界相接，包括两份区域相等的情形。 */
    cosmos_dimension contact = r.cells[COSMOS_BOUNDARY][COSMOS_BOUNDARY];
    (void)contact;
}
```

`cells` 的行对应左侧，列对应右侧，位置按内部、边界、外部排列。每格给出对应点集的最高维，空为 −1，点为 0，曲段为 1，面积为 2。交换左右得到转置矩阵。

| 几何问题 | 读取字段 |
|---|---|
| 是否有公共点 | `intersects`，闭交最高维见 `intersection_dimension` |
| 是否只在边界接触 | `touches`，闭交维度为 0 或 1 |
| 左侧是否覆盖全部右侧 | `covers`，允许贴边。反向用 `covered_by` |
| 右侧是否非空并完全落入左侧开内部 | `contains_in_interior` |
| 是否为同一集合 | `same_set`，两空也相等 |
| 是否有共同内部且互不覆盖 | `overlaps` |

任何区域都覆盖空集。判定“非空并贴边包覆”时同时检查相交，可排除空右侧。[九格关系 C11 示例](../../scripts/bridge/region-relation.c)给出孔内孤岛、圆弧外切和两空区域的完整矩阵。

### 读取普通交的各维几何

区域可来自 `round_union`、`take_round_region`、外扩、布尔或普通造面。用 `cosmos_v1_intersection_all` 求闭集的普通交。两个区域中至少有一个代数区域时，报告种类为 `COSMOS_KIND_ALGEBRAIC_INTERSECTION`。例如两条直走线共边、一对焊盘外切、另一对焊盘重叠，`shape.dimension` 为 2。这个数只表示最高维度，读取共边与孤点还需查看分项。

- 只需最短距离时，将整个报告作为 `cosmos_v1_distance_between` 的 `COSMOS_OPERAND_SET` 操作数。共边和孤点也参与比较。
- 需要单独几何时，预留三个槽，调用 `cosmos_v1_take_parts`。按顺序取得代数区域、接触曲段、孤点。后两项共用 `COSMOS_KIND_EROSION_CURVES` 和 `COSMOS_KIND_EROSION_POINTS` 的读取接口。空项也有句柄。成功后原报告失效，三个句柄须分别释放。
- 面积和长度分别对区域及曲段调用 `cosmos_v1_measure`。整份代数报告与各分项都可用 `cosmos_v1_project_algebraic` 投影。只关心正面积重叠时可直接用 `cosmos_v1_intersection`，仅共边或仅相切时得到空区域。

[完整 C11 示例](../../scripts/bridge/algebraic-intersection.c)包含同一份交集的三种分量、交换操作数、预取消以及槽位不足时的重试。

### 走线与铜区的截段和边界接触

同一组走线中，一条直线穿过半径 3 nm 的圆盘中心，另一条与盘外切。用 `round_union` 建立该代数区域，可按需要选择结果。

| 需要的几何 | 调用 | 示例结果 |
|---|---|---|
| 被材料覆盖的正长部分 | `intersection` | 一条直径 |
| 在材料外的部分，保留切口端点 | `difference`，线集在左 | 穿越线的两段和整条切线 |
| 全部覆盖，包括只接触一个点 | `intersection_all` | 直径及独立切点 |
| 只接触真边界的位置 | `intersect_boundaries` | 直径两端及独立切点 |

前两项返回 `COSMOS_KIND_EROSION_CURVES`，可直接测长。后两项返回 `COSMOS_KIND_ALGEBRAIC_WIRE_INTERSECTION`，可以整份作 `SET` 求距。`shape.edges` 和 `shape.points` 分别统计曲段和孤点，切口随曲段读取。保留两个空槽调用 `take_parts`，输出依次为 0、解析曲段和孤点表。后两项即使为空也各自释放。可对整份报告、解析曲段或孤点表调用 `cosmos_v1_project_algebraic`。

`intersect_boundaries` 也接受两份普通或代数区域，只取双方真边界的共同部分。孔壁或岛边重合时保留共段，段上的点不再另列。普通区域与线集用 `intersection`、`difference` 仍返回线集，用 `intersection_all` 返回 `COSMOS_KIND_WIRE_INTERSECTION`。参见[线面求交 C11 示例](../../scripts/bridge/algebraic-wire.c)。

## 查询一批成品材料的邻居和违规

[静态场景示例](../../scripts/bridge/scene.c)把带孔铜区、两个局部焊盘、一条圆端走线和远处焊盘作为五件独立材料。调用 `cosmos_v1_query_scene` 后可释放输入句柄。报告保留业务标识、原号、九格、冲突和精确见证。要继续查询完整普通交，请保留相应几何。所有位置从 0 开始。

| 问题 | 操作 |
|---|---|
| 一条走线附近有哪些对象 | `scene_object` 读关联数，`scene_incident` 取行号，`scene_pair` 检查 `neighbor`。半径内含等号 |
| 两件材料是相切还是覆盖 | 读取行中 `relation`，较小原号对应矩阵的行。点接触、共边和共同开面分别是 0、1、2 维 |
| 哪些规则失败 | 遍历行内 `conflicts`，用 `scene_conflict` 取原规则号，再用 `scene_rule` 读回原方向与限值。全批在前，指定在后，重复条件保留 |
| 最近点在哪里 | `scene_witness` 传 `COSMOS_SCENE_MATERIAL`，或为正包覆余量传 `COSMOS_SCENE_BOUNDARY`。未记录的量测写零。非零句柄用 `compare_distance`、`distance_pair` 和 `distance_node`，使用后独立释放 |

两个规则端都填 `COSMOS_SCENE_ALL` 表示全批，两端也可分别指定对象原号。包覆和严格内含需要显式方向。每对只返回一次，明确指定的远端对、半径外违反全批规则的对象对同样会列出。禁入排除任何公共点，禁止共同开面允许边界接触。零净距下限允许相交。空材料没有距离，满足净距下限。含界包覆允许空内件，严格内含不允许空内件。

示例中的孔中焊盘距孔壁 6 nm，超过 3 nm 的邻域半径，仍会触发 7 nm 的净距规则。铜区内焊盘到铜区的材料距离为零，量到真边界则有 2 nm 余量。报告内的见证按原号顺序任选一组达值点，公共点不能直接定位未被包覆部分。

## 按走线原方向读取铜区和孔壁

用 `cosmos_v1_trace_wire_visits(ctx, wire, region, &report)` 查询同一坐标系内的线集和普通或代数区域。成功后可释放两个输入。报告保留原始方向，相同几何的往返经过各读一次。参见[完整 C11 示例](../../scripts/bridge/wire-visits.c)。

1. `wire_visit_summary` 给出展平来源数、实际经过数、规范线边和规范分段行数，以及本次材料的分量计数。用 `wire_visit_range` 按线集的来源号取 `first` 和 `count`。来源号沿用输入线集，派生线集使用它自身的来源。
2. `wire_visit` 按全局经过号从 `first` 读到 `first + count` 之前。每条记录的坐标、弧向和两端都按实际行进方向给出。`row` 是规范行号，反向重走同一段时它可以相同，`reversed` 相反。
3. `middle` 只描述去掉两端的开段。沿边界时，`piece` 是材料原片号，`material_on_left` 表示沿当前方向材料在左侧。用 `location_piece` 查该片所属开材料、闭材料和补集，补集号 0 表示无界外部，正数表示孔。
4. `endpoints[0]` 和 `endpoints[1]` 分别描述起点和终点。对每一端按 `piece_count` 调用 `wire_visit_hit`，取得接触的所有材料原片。经过顶点可能同时命中多片。切点两旁的开段可以都在外部。

例如沿矩形底边向右再原路返回，报告有 1 个规范行、2 次经过。两次行进的材料侧相反。读取精确坐标时使用各次记录本身的标量定位符。分量号只属于本次报告，释放报告后标量失效。

### 读原轮廓及材料出入

用 `wire_visit_contour_count` 取得轮廓数。对每个轮廓调用 `wire_visit_contour`，从 `first_source` 起读取 `source_count` 个来源，从 `first_visit` 起读取 `visit_count` 次经过。`closure` 保留输入的开闭声明。

`wire_visit_junction(ctx, report, i, end, &j)` 读取经过 i 的起点 0 或终点 1。沿 `incoming` 与 `outgoing` 可回查接点两边的行。开放起点缺入行，开放终点缺出行，缺项为 `COSMOS_ABSENT`。两端坐标重合的开放折返仍有独立起终点。声明闭合时，末行的终点和首行的起点返回同一个接点。

`transition` 区分进入、离开、沿边行进以及触碰后返回原分量或换到另一分量。例如两块铜仅在一个顶点相接，沿对角线从一块内部走到另一块内部时得到 `COSMOS_WIRE_INTERIOR_CHANGE`。接点处的四条原边可按同一行和端号逐条读取。参见[十二类接点示例](../../scripts/bridge/wire-junction.c)。

### 只累计经过指定铜区或孔的长度

`cosmos_v1_measure_wire_visits` 从自持经过报告读取全局行范围。量整个报告时，传入 0 和 `summary.visits`。量一个来源时，使用 `wire_visit_range` 给出的 `first` 和 `count`。两种情况下都按每次实际经过计长，反向重走也计正长，跨来源不补连接线。

| 计长范围 | scope 常量，前缀为 `COSMOS_VISITS_` | component |
|---|---|---|
| 全部经过 | `ALL` | 0 |
| 全部开内部、真边界、补集或闭材料 | `INTERIOR`、`BOUNDARY`、`COMPLEMENT`、`MATERIAL` | 0 |
| 指定开内部或闭材料 | `INTERIOR_COMPONENT`、`CLOSED_COMPONENT` | 本报告内的对应分量号 |
| 无界外部或指定孔 | `COMPLEMENT_COMPONENT` | 0 为无界外部，正数为孔号 |

只按开段归属计长。仅在一个点上与边界相切时，边界经过长度为零。成功返回的量测句柄可在报告释放后独立读取。用 `measure_words` 和 `COSMOS_NANOMETRE` 取上下界。区间宽度至多为 2 的负 `width_bits` 次方纳米，换算时取实际的 `fraction_bits`。

[计长示例](../../scripts/bridge/wire-visit-length.c)中，一条 24 nm 的线横穿带孔矩形，另有 20 nm 沿外边、8 nm 沿孔壁。总行程 52 nm，其中开内部 12 nm，边界 28 nm，孔内 8 nm，无界外部 4 nm。闭材料内的行程为 40 nm。

### 按原轮廓找出每段连续行程

在[闭合走线穿过两个铜区的示例](../../scripts/bridge/wire-runs.c)中，走线从左侧铜区内出发，经过右侧铜区后回到起点。左侧铜区的部分在经过表中分居首尾。按 `COSMOS_VISITS_MATERIAL` 提取可得两项，第一项把尾部的两行和首部的一行合在一起，长度为 16 nm。

1. 对同一份报告指定轮廓、`scope` 和 `component`。先用 `cosmos_v1_wire_runs` 传入 `NULL, 0, &count` 取得项数。按项数检查容量并准备数组，再用相同条件填入全部记录。数组容量以记录为单位，容量不足返回 `COSMOS_RANGE`，数组和计数都保持原值。
2. `POINT` 用 `point_visit` 和 `point_end` 回查孤立接点。`SPAN` 按全局经过号先读 `first`，再读非空的 `second`。两端是否入选分别看 `start_included` 和 `end_included`。闭合轮廓缺一个点仍为 `SPAN`。只有整条闭合轮廓都入选才返回 `CYCLE`。
3. 需要从经过定位行程时，用 `cosmos_v1_wire_run_memberships` 同样分两步读取。结果按本轮廓的 `visit_count` 排列，偏移 i 对应 `first_visit + i`。起点、开部、终点分别给出上一步的项号，未选中为 `COSMOS_ABSENT`。没有入选行程时仍返回全部经过的记录。
4. 量测某项时，给 `cosmos_v1_measure_wire_run` 传入相同条件、从零开始的项号和精度。跨缝的两段共同验收长度区间，孤点长度精确为零。长度句柄可以在报告释放后独立读取。

三项调用都从报告重新提取目录，查数也接受取消。批量读取无需新槽，量测需要一个结果槽。若要逐项计长，单个非空行范围可直接用 `measure_wire_visits` 配合 `COSMOS_VISITS_ALL`。只有第一项可能跨缝且含两个正长范围，此时用 `measure_wire_run` 可以避免自行合并两份误差。

## 量取穿过圆孔的实际截面

[圆孔截面示例](../../scripts/bridge/line-section.c)从矩形铜区扣掉半径 3 nm 的圆孔。横轴 O=(0,0)、d=(1,0) 上的材料是 [−8,−3] 和 [3,8]，两个孔壁端点均保留。正交投影则覆盖 [−8,8]。

将普通区域或代数区域、四个规范有理分量及其幅值传给 `cosmos_v1_section_on_line`。参数布局和 `cosmos_v1_project` 相同。返回独立的 `COSMOS_KIND_ALGEBRAIC_PROJECTION`，即使源材料为普通区域也用 `cosmos_v1_algebraic_projection_interval` 读取。释放原区域后仍可比较端点、量测和做同帧集合运算。

截面按整条直线计算。沿材料边界时保留共线段，仅与外圆相切时保留单点。与材料分离时得到有效空参数集。对非区域句柄返回 `COSMOS_BAD_HANDLE`，失败时不写回输出。

## 定位最窄铜段和内部间隙

[最小宽度示例](../../scripts/bridge/projection-width.c)用 `cosmos_v1_projection_compare_minimum_width` 对同一圆孔的截面和正交投影分别判限。输入是一份普通或代数投影，限值为无符号整纳米数。判断测量线上的实际铜段时请使用 `cosmos_v1_section_on_line` 的结果。

| 查询范围 | 候选与定位 |
|---|---|
| `COSMOS_WIDTH_OCCUPIED` | 只计正长占用。用 `first_index` 读取原区间，单点仍占原行号 |
| `COSMOS_WIDTH_INTERNAL_GAP` | 只计有界开间隙。取行 `first_index` 的终点和下一行的起点，孤点分隔两侧间隙 |

结果 `cosmos_projection_minimum` 的 `tie_count` 是达到最小值的总处数。为零时没有适用结果，四个字段全零。非零时 `first_index` 是最早的原下标，`order` 为 −1、0、1，分别表示小于、等于、大于限值。示例中两段宽度均为 5 nm，间隙为 6 nm。查占用并与 5 nm 比较得到两处相等，查间隙并与 7 nm 比较得到一处小于。调用不创建句柄，失败时输出保持原值。读取端点前保留原投影。

## 读取代数投影的高次端点

[圆盘截片示例](../../scripts/bridge/algebraic-projection.c)把半径为 4+√8 nm 的圆盘沿 y=1 nm 裁开，保留上部材料。取锚点 (0, 0)、方向 (1, 0)，横向投影的右端为 √(23+16√2)。用 `cosmos_v1_algebraic_projection_compare_integer` 分别与 6 和 7 比较，依次得到 1 和 −1。这个判断无需把根式转换成浮点数。

1. 把 `COSMOS_KIND_ALGEBRAIC_REGION` 句柄交给 `cosmos_v1_project_algebraic`。输入帧的有理数描述与 `project` 相同。成功得到 `COSMOS_KIND_ALGEBRAIC_PROJECTION`，可以释放区域与输入字表。
2. 用 `cosmos_v1_projection_info` 读帧和区间数。序号从零开始。对每行用 `cosmos_v1_algebraic_projection_interval` 读两个端点的根编号、节点数和单点标记。相邻两行之间是开净空。第一个起点与最后一个终点给出非空投影的外包。
3. 按 `{投影句柄, 行号, 端号, 0}` 填写 `cosmos_projection_endpoint`。端号 0 是起点，1 是终点。参数与整数用上述整数接口比较，两个参数用 `cosmos_v1_algebraic_projection_compare` 比较。输出 −1、0、1 分别表示小于、等于、大于。比较不同帧的参数数值不能判定实际位置先后。
4. 要读取表达式，对一个端号 e，按 `0 ≤ i < nodes[e]` 调用 `cosmos_v1_algebraic_projection_node`。子节点总在当前节点之前。节点类型为有理数、加、减、乘或非负实平方根，每个有理项由 `coefficient` 定位，用 `scalar_words` 读取常数。该端点的参数为 `roots[e][0]` 所指的值除以 `roots[e][1]` 所指的正值。节点编号只在本端点内有效。释放投影后，原帧和系数定位随之失效。

普通投影用 `project` 创建、`projection_interval` 读取。两类投影均可换帧和计长。交并、净距与最短连接段要求两侧同类且同帧。混用普通和代数投影返回 `COSMOS_BAD_HANDLE`。

## 投影完整的代数普通交和内缩结果

[整份投影与逐项合并的对照](../../scripts/bridge/projection-parts.c)中，两块材料同时有面积重叠、共边和孤立接触。沿 x 轴投影整份普通交可得 [0, 5]、[10, 16] 和单点 30。若只投影面积分项，结果只有 [0, 5]。

把代数区域普通交、线面代数普通交、真边界交或完整内缩报告传给 `cosmos_v1_project_algebraic`，即可得到全部维度的占用。投影只借用报告。随后仍可 `take_parts` 并单独投影任一有效分项。将各分项投到同一参数帧再做 `union`，结果与整份投影相同。真边界交与线面普通交的二维分项为零句柄，须跳过。已定义的空分项可以投影，仍产生需要释放的空投影。

## 投影凸内缩的可行中心

`cosmos_v1_convex_inset` 采用 `COSMOS_CONVEX_ORDINARY` 时，圆盘的全部可行中心可以是一个点或一条闭线段。把返回的句柄直接交给 `cosmos_v1_project_algebraic`。若已采用 `COSMOS_CONVEX_REGULAR`，只剩点或线段时得到空代数区域，投影也为空。

[凸内缩示例](../../scripts/bridge/projection-parts.c)用半径 1 nm 的圆盘测量两个矩形。在 2 nm × 2 nm 的正方形内，沿 x 轴仅有一个可行位置 1。在 6 nm × 2 nm 的矩形内，沿 x 轴保留 [1,5]。释放原句柄后仍可读取投影。

## 让普通走线和代数铜区共用投影

[普通走线和圆焊盘的净距示例](../../scripts/bridge/projection-lift.c)中，沿 x 轴的走线投影为 [8,12]，焊盘投影为 [−5,5]。`cosmos_v1_projection_to_algebraic` 读取普通投影 `COSMOS_KIND_PROJECTION`，返回独立的 `COSMOS_KIND_ALGEBRAIC_PROJECTION`。帧和每个参数值保持不变，原句柄仍然有效，两个句柄分别释放。

转换后，两侧都用代数投影。若锚点或方向不同，先确认在同一直线上并调用 `cosmos_v1_projection_reframe` 统一帧。用 `cosmos_v1_projection_compare_gap` 判定净距恰好为 3 nm，也可用 `cosmos_v1_projection_closest_span` 取得最短连接段 [5,8]。直接混用不同类型的投影会返回 `COSMOS_BAD_HANDLE`。

## 统一投影帧并合并占用

两份投影在同一条直线上但使用不同锚点或刻度时，可用 `cosmos_v1_projection_reframe` 统一参数帧。传入投影句柄和目标帧的四个有理数，描述与字表的写法同 `project`。新句柄保留实际点集。方向反转会同时反转区间的排列和每对端点。若目标直线平移到了另一条平行线或与原直线斜交，即使输入为空也会返回 `COSMOS_BAD_ARGUMENT`。

例如沿 x 轴的占用为 [0, 4] 和单点 10，改用 `x = 12 − 2t` 后，按参数从小到大读出单点 1 和 [4, 6]。总占用仍为 4 nm。换回 `x = t` 后，与 [4, 8] 的集合运算如下。

| 对两个同帧投影的调用 | 结果 |
|---|---|
| `cosmos_v1_union` | [0, 8] 和单点 10，总占用 8 nm |
| `cosmos_v1_intersection` | 单点 4，长度为零 |
| `cosmos_v1_difference`、`cosmos_v1_xor` | 返回 `COSMOS_BAD_HANDLE`，闭区间不能完整表示一般带开端点的差集 |

换帧、并集和交集都不消耗输入。成功产生的新句柄独立释放。若只有直线相同而参数帧不一致，先换帧再做集合运算或间距判定。

## 判断两个投影之间的净距

选用同一锚点和完全相同的方向向量，确保两侧均为普通投影或均为代数投影。若只有一侧是普通投影，可先用 `cosmos_v1_projection_to_algebraic` 转换这一侧。只需判断净距时，调用 `cosmos_v1_projection_compare_gap`，传入两个投影句柄、整纳米限值和一个 `cosmos_projection_comparison` 输出地址。成功后按下表解释。

| has_pair | order | 含义 |
|---|---|---|
| 0 | 0 | 至少一侧为空，没有最近对 |
| 1 | −1 | 最小间距小于限值 |
| 1 | 0 | 最小间距等于限值 |
| 1 | 1 | 最小间距大于限值 |

例如沿方向 (3, 4) 投影，参数 0 与参数 2 相距 10 nm。若限值为 10 nm，比较结果为 `{1, 0}`。投影间距是原几何间距的下界。两侧均非空且投影间距达到限值时，原几何也达到。投影间距不足时需要继续检查原几何。

需要定位时，用 `cosmos_v1_projection_closest_span` 取得独立投影句柄。读取区间数，0 表示没有最近对，1 表示有一条最近段。若 `is_point` 为真，投影有公共点，间距为零。否则按 `Q = O + t d` 从两个端点参数得到足点，也可用 `measure` 取得长度区间。记录按参数递增排列，不能按端点顺序推断来自哪个输入。用完后调用 `release` 释放句柄，包括空结果。

SDK 按 `MIT OR Apache-2.0` 发布。两份许可文本位于分发目录根部。
