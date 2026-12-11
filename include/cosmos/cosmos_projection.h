#ifndef COSMOS_PROJECTION_H
#define COSMOS_PROJECTION_H

enum {
    COSMOS_GRID_TABLE_POINTS = 0,
    COSMOS_GRID_TABLE_EDGES = 1,
    COSMOS_GRID_TABLE_WALKS = 2,
    COSMOS_GRID_TABLE_COMPONENTS = 3,
    COSMOS_GRID_TABLE_MEMBERS = 4,
    COSMOS_GRID_TABLE_SOURCES = 5,
    COSMOS_GRID_TABLE_SUBINTERVALS = 6,
    COSMOS_GRID_TABLE_CLAIMS = 7
};

typedef struct cosmos_grid_info {
    uint64_t counts[8];
    int64_t origin_nm[2];
    uint32_t pitch_nm;
    uint32_t flags;
} cosmos_grid_info;

typedef struct cosmos_grid_row {
    uint64_t values[13];
} cosmos_grid_row;

enum {
    COSMOS_SWEEP_FROM_ENDPOINTS = 0,
    COSMOS_SWEEP_SHORT = 1,
    COSMOS_SWEEP_LONG = 2,
    COSMOS_SWEEP_FULL = 3
};

typedef struct cosmos_display_edge {
    double coordinates[2][2], center[2], radius;
    uint32_t kind, sweep;
} cosmos_display_edge;

typedef struct cosmos_display_pair {
    double squared_distance, left[2], right[2];
} cosmos_display_pair;

/*
 * 网格完整表的编号与 counts 下标一致。flags 的位 0 表示存在普通区域分量目录。
 * 以下每行依次列出 values 有效字段。带符号格号按 int64_t 位模式交付。
 *
 * POINTS: 格 x、格 y、真点号、合并标志、来源种类、a、b、c。
 *   0 原点号 a，1 边 a 与端 b，2 边 a、子区间 b 与端 c。
 * EDGES: 起点号、终点号、格圆心 x、格圆心 y、格半径、kind、flags、游走号、
 *   后继边、左分量、右分量、首子区间、子区间数。
 * WALKS: 首边、边数、左分量。
 * COMPONENTS: 种类（0 外部，1 材料内部，2 孔）、首成员、成员数。
 * MEMBERS: 普通区域分量的一个成员，内部分量为游走号，外部及孔为边号。
 * SOURCES: 原轮廓号、轮廓内片段号、闭合标志、前片段号、后片段号。
 * SUBINTERVALS: 边号、边内子区间号、起点号、终点号、首声明、声明数。
 * CLAIMS: 来源号、方向（0 同向，1 反向）。
 *
 * 缺省引用及尾部未使用字段以 COSMOS_ABSENT 表示。其他字段中 0 是正常值。
 */
COSMOS_API cosmos_status cosmos_v1_grid_info(cosmos_context *ctx, cosmos_handle grid, cosmos_grid_info *out);
COSMOS_API cosmos_status cosmos_v1_grid_rows(
    cosmos_context *ctx, cosmos_handle grid, uint32_t table, uint64_t first, uint32_t count, cosmos_grid_row *out);

/*
 * 显示投影以连续世界 nm 坐标交付，平方距以平方 nm 计。弧保留解析中心、半径及方向。
 * 常规弧从端点和方向决定扫掠，近重合弧给出精确分支。显示域超限保持原输出。
 */
COSMOS_API cosmos_status cosmos_v1_display_edges(
    cosmos_context *ctx, cosmos_handle object, uint64_t first, uint32_t count, cosmos_display_edge *out);
COSMOS_API cosmos_status cosmos_v1_display_pair(
    cosmos_context *ctx, cosmos_handle distance, cosmos_display_pair *out);

#endif
