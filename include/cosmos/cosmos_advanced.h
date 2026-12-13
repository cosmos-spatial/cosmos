#ifndef COSMOS_ADVANCED_H
#define COSMOS_ADVANCED_H

typedef struct cosmos_topology_row { uint64_t values[13]; } cosmos_topology_row;
typedef struct cosmos_network_info { uint64_t counts[6]; } cosmos_network_info;
typedef struct cosmos_part_info { uint64_t face, points, edges, walks, components; } cosmos_part_info;
typedef struct cosmos_wire_subinterval { cosmos_scalar coordinates[4]; uint64_t claims; } cosmos_wire_subinterval;

enum {
    COSMOS_NETWORK_HALVES = 0,
    COSMOS_NETWORK_OUTGOING = 1,
    COSMOS_NETWORK_SOURCES = 2,
    COSMOS_NETWORK_EDGES = 3,
    COSMOS_NETWORK_CLAIMS = 4
};

/*
 * network 增持原精确线集，可在释放输入后读取。face 只提取有界面，面号 0 报
 * BAD_ARGUMENT，超过实际面数报 RANGE。polygonize 与 split 返回自持分件批。
 * part 按分件序号取得独立普通区域，part_info 交付原真面号。
 * network_info.counts 依次为顶点、规范边、半边、全部真面、来源片段和轮廓数量。
 * exact_point 与 exact_edge 可直接按规范编号读 Network，出边环与原始来源另按表读取。
 *
 * HALVES: 规范边、起点、终点、双生半边、左后继、左面、右面、方向（0 正向）。
 * OUTGOING: subject 是点号，按真环序列出一个出半边号。
 * SOURCES: 原轮廓号、轮廓内片段号、闭合标志、前片段号、后片段号。
 * EDGES: 规范起点、终点、子区间数。
 * CLAIMS: subject 用高 32 位边号和低 32 位子区间号，列出来源号、方向（0 同向）。
 * SOURCES、EDGES、CLAIMS 和 wire_subinterval 也接收普通线集。缺省用 COSMOS_ABSENT。
 */
COSMOS_API cosmos_status cosmos_v1_network(cosmos_context *ctx, cosmos_handle wire, cosmos_handle *out);
COSMOS_API cosmos_status cosmos_v1_face(cosmos_context *ctx, cosmos_handle net, uint64_t face, cosmos_handle *out);
COSMOS_API cosmos_status cosmos_v1_polygonize(cosmos_context *ctx, cosmos_handle net, cosmos_handle *out);
COSMOS_API cosmos_status cosmos_v1_merge_faces(cosmos_context *ctx, cosmos_handle net, cosmos_handle *out);
COSMOS_API cosmos_status cosmos_v1_split(
    cosmos_context *ctx, cosmos_handle material, cosmos_handle splitter, cosmos_handle *out);
COSMOS_API cosmos_status cosmos_v1_part_count(cosmos_context *ctx, cosmos_handle parts, uint64_t *out);
COSMOS_API cosmos_status cosmos_v1_part_info(cosmos_context *ctx, cosmos_handle parts, uint64_t index, cosmos_part_info *out);
COSMOS_API cosmos_status cosmos_v1_part(cosmos_context *ctx, cosmos_handle parts, uint64_t index, cosmos_handle *out);
COSMOS_API cosmos_status cosmos_v1_network_info(cosmos_context *ctx, cosmos_handle net, cosmos_network_info *out);
COSMOS_API cosmos_status cosmos_v1_network_rows(
    cosmos_context *ctx, cosmos_handle owner, uint32_t table, uint64_t subject,
    uint64_t first, uint32_t count, cosmos_topology_row *out);
COSMOS_API cosmos_status cosmos_v1_wire_subinterval(
    cosmos_context *ctx, cosmos_handle owner, uint32_t edge, uint32_t index, cosmos_wire_subinterval *out);

typedef struct cosmos_disk { cosmos_point center; uint32_t diameter_nm; } cosmos_disk;
typedef struct cosmos_round_segment { cosmos_point center[2]; uint32_t diameter_nm; } cosmos_round_segment;
typedef struct cosmos_contact_row { uint64_t indices[2]; int32_t relation, dimension; } cosmos_contact_row;
typedef struct cosmos_contact_info {
    uint64_t rows, closed_box_pairs, borrowed_bytes, peak_controlled_bytes, result_allocation_bytes;
    uint32_t kind, reserved;
} cosmos_contact_info;

enum {
    COSMOS_DISK_EXTERNAL_TANGENT = 0,
    COSMOS_DISK_CROSSING = 1,
    COSMOS_DISK_FIRST_CONTAINS_TANGENT = 2,
    COSMOS_DISK_SECOND_CONTAINS_TANGENT = 3,
    COSMOS_DISK_FIRST_CONTAINS = 4,
    COSMOS_DISK_SECOND_CONTAINS = 5,
    COSMOS_DISK_COINCIDENT = 6
};
enum { COSMOS_ROUND_LESS = -1, COSMOS_ROUND_EQUAL = 0, COSMOS_ROUND_GREATER = 1, COSMOS_ROUND_EMPTY = 2 };
enum { COSMOS_CONTACT_DISKS = 0, COSMOS_CONTACT_ROUND = 1 };

/*
 * 圆盘圆心和圆端直段端点均为 P0。直径和阈值以整 nm 计，奇数直径精确保留
 * 半纳米半径。零直径为空，正直径零长中心段为盘。compare_round 和 round_clearances 的中心支撑限于直段。
 * 对命中行，圆盘保留原位置且小编号在前；圆端保留左、右原位置，记录小于或等于阈值。
 * 圆端行的 dimension 为 -1。左右只读批可共享。结果行顺序无合同，空报告仍有有效句柄。
 */
COSMOS_API cosmos_status cosmos_v1_disk_union(
    cosmos_context *ctx, const cosmos_disk *input, uint32_t count, cosmos_handle *out);
COSMOS_API cosmos_status cosmos_v1_disk_contacts(
    cosmos_context *ctx, const cosmos_disk *input, uint32_t count, cosmos_handle *out);
COSMOS_API cosmos_status cosmos_v1_compare_round(
    cosmos_context *ctx, cosmos_round_segment left, cosmos_round_segment right, uint32_t threshold_nm, int32_t *out);
COSMOS_API cosmos_status cosmos_v1_round_clearances(
    cosmos_context *ctx, const cosmos_round_segment *left, uint32_t left_count,
    const cosmos_round_segment *right, uint32_t right_count, uint32_t threshold_nm, cosmos_handle *out);
COSMOS_API cosmos_status cosmos_v1_contact_info(cosmos_context *ctx, cosmos_handle owner, cosmos_contact_info *out);
COSMOS_API cosmos_status cosmos_v1_contact_rows(
    cosmos_context *ctx, cosmos_handle owner, uint64_t first, uint32_t count, cosmos_contact_row *out);

/* 两种支撑输入标记。COSMOS_ROUND_POINT 还标识 cosmos_round_contact 的孤点行。 */
enum { COSMOS_ROUND_POINT = 3, COSMOS_ROUND_CIRCLE = 4 };
typedef struct cosmos_round_support {
    cosmos_point start, end, center;
    uint32_t kind, diameter_nm;
} cosmos_round_support;

/*
 * 同一 P0 坐标系下整批造面，返回自持的代数区域。所有字段初始化，未用点忽略。
 * COSMOS_ROUND_POINT 用 start。COSMOS_SEGMENT 用相异的 start、end。
 * COSMOS_ARC_CCW 和 COSMOS_ARC_CW 还用 center，两个端点须相异且到圆心等距。
 * COSMOS_ROUND_CIRCLE 用 center 和相异的圆上点 start，表示整条圆周。
 * 每条支撑按自身直径的一半加宽，奇数直径保留半纳米半径。
 * 零直径仍检查支撑，但不贡献材料。空批和全零批得到有效空区域。
 * count 是 uint32_t 项数，实际容量受工作集及表示限制。失败保持输出。
 */
COSMOS_API cosmos_status cosmos_v1_round_union(
    cosmos_context *ctx, const cosmos_round_support *input, uint32_t count, cosmos_handle *out);

/* 完整加宽形状在目标中的位置。接触包覆、跨界和外侧相触都可有零间距。 */
enum {
    COSMOS_PLACEMENT_EMPTY = 0,                /* 零直径 */
    COSMOS_PLACEMENT_STRICTLY_INSIDE = 1,      /* 闭形状完全位于材料开内部 */
    COSMOS_PLACEMENT_COVERED_WITH_CONTACT = 2, /* 被包覆且触及真实边界 */
    COSMOS_PLACEMENT_STRADDLES = 3,            /* 开内部同时含材料内点和外点 */
    COSMOS_PLACEMENT_TOUCHES = 4,              /* 相遇但没有共同内部 */
    COSMOS_PLACEMENT_DISJOINT = 5              /* 正宽形状与材料分离 */
};

enum {
    COSMOS_GAP_NO_PAIR = 0,      /* 零直径或空目标 */
    COSMOS_GAP_EXACT_NM = 1,     /* 恰为 lower_nm */
    COSMOS_GAP_BETWEEN_NM = 2,   /* 严格在 lower_nm 与 lower_nm + 1 之间 */
    COSMOS_GAP_BEYOND_LIMIT = 3  /* 严格大于 limit_nm */
};

typedef struct cosmos_round_boundary_gap {
    uint32_t placement, gap_kind, lower_nm; /* 无点对或超限时 lower_nm 为 0 */
} cosmos_round_boundary_gap;

/* 逐项计算到普通或代数区域全部真实边界的最小间距，含孔壁和岛边。
 * 支撑及坐标同 round_union，每项独立保留原序。limit_nm 为整纳米上限，含等号。
 * 输入完整只读，输出独占可写，各为单一分配内互不重叠的 count 项数组。
 * 空批允许两数组为 NULL，仍核验区域。无需空槽。失败保留整个输出。 */
COSMOS_API cosmos_status cosmos_v1_round_boundary_gaps(
    cosmos_context *ctx, cosmos_handle region, const cosmos_round_support *input,
    uint32_t count, uint32_t limit_nm, cosmos_round_boundary_gap *out);
#include "cosmos_round_boundary.h"

/*
 * 两批分别按 round_union 解释。每批内重复覆盖只计一次，空侧表示空集。
 * 只读数组可相同或部分重叠。左右各按自身下标解释，先校验左批，再校验右批。
 * 两个函数均只需一个结果槽。失败不改写输出。
 * round_boolean 给出二维正则并、交、左减右或异或。返回自持的代数区域。
 * round_intersection_all 还保留面外接触曲段与孤点，返回 COSMOS_KIND_ALGEBRAIC_INTERSECTION。
 * 整体可作 distance_between 的 SET 操作数，也可按 intersection_all 的约定移交三个分项。
 */
COSMOS_API cosmos_status cosmos_v1_round_boolean(
    cosmos_context *ctx, cosmos_boolean_op operation, const cosmos_round_support *left, uint32_t left_count,
    const cosmos_round_support *right, uint32_t right_count, cosmos_handle *out);
COSMOS_API cosmos_status cosmos_v1_round_intersection_all(
    cosmos_context *ctx, const cosmos_round_support *left, uint32_t left_count,
    const cosmos_round_support *right, uint32_t right_count, cosmos_handle *out);

/*
 * 与 round_union 同一批次合同。返回专用报告，shape 给出规范边数 edges 和闭游走数
 * walks。报告非空时 dimension 为 2，空时为 -1。每条规范边至少有一个正长子片。
 * 先按 piece 读 index=0 取得 span_count。walk 和 next 是所属游走及规范后继边号。
 * 材料在左。子片坐标依次为起点 x、y 和终点 x、y。SEGMENT 载体为 ax+by=c
 * 的 a,b,c。ARC_CCW/CW 载体为圆心两坐标及平方半径。标量仅在报告存活期间可读。
 */
typedef struct cosmos_round_span {
    cosmos_scalar coordinates[4], carrier[3];
    uint64_t walk, next, span_count, source_count;
    uint32_t kind, reserved;
} cosmos_round_span;

COSMOS_API cosmos_status cosmos_v1_trace_round_union(
    cosmos_context *ctx, const cosmos_round_support *input, uint32_t count, cosmos_handle *out);
COSMOS_API cosmos_status cosmos_v1_round_trace_span(
    cosmos_context *ctx, cosmos_handle report, uint64_t piece, uint64_t index, cosmos_round_span *out);

/*
 * 片号、子片号、行内位置与来源号均从零开始。按升序读取覆盖整个开子片的
 * 输入原号，重复输入分别保留，只有端点相触者不计入。每批至多 COSMOS_MAX_GRID_BATCH 项。
 * count=0 可传 NULL，此时 first 可等于 source_count。错误不写输出。
 */
COSMOS_API cosmos_status cosmos_v1_round_trace_sources(
    cosmos_context *ctx, cosmos_handle report, uint64_t piece, uint64_t index,
    uint64_t first, uint32_t count, uint32_t *out);

/*
 * 两批正则布尔和有向边界来源一起交付，操作码及只读数组共享规则同 round_boolean。
 * 报告种类为 COSMOS_KIND_ROUND_BOOLEAN_TRACE。shape、规范片和子片的下标、
 * walk、next、span_count、kind、coordinates 和 carrier 的含义同单批追溯。
 * 两列各用本批内从零开始的原号。某批在该开子片两侧的材料归属相同时，该列为空。
 * left_count、right_count 分别为两列长度。反向位表示该批材料在成品有向边的右边，
 * 与输入中心线的走向无关。空列对应位为 0。
 */
enum { COSMOS_ROUND_LEFT = 0, COSMOS_ROUND_RIGHT = 1 };
enum { COSMOS_ROUND_LEFT_REVERSED = 1, COSMOS_ROUND_RIGHT_REVERSED = 2 };
typedef struct cosmos_round_boolean_span {
    cosmos_scalar coordinates[4], carrier[3];
    uint64_t walk, next, span_count, left_count, right_count;
    uint32_t kind, reverse_mask;
} cosmos_round_boolean_span;

COSMOS_API cosmos_status cosmos_v1_trace_round_boolean(
    cosmos_context *ctx, cosmos_boolean_op operation, const cosmos_round_support *left, uint32_t left_count,
    const cosmos_round_support *right, uint32_t right_count, cosmos_handle *out);
COSMOS_API cosmos_status cosmos_v1_round_boolean_span(
    cosmos_context *ctx, cosmos_handle report, uint64_t piece, uint64_t index, cosmos_round_boolean_span *out);
/* side 取 COSMOS_ROUND_LEFT 或 COSMOS_ROUND_RIGHT。单次至多 COSMOS_MAX_GRID_BATCH 个原号。
 * 从所选列内 first 处开始，升序读取。零项允许 NULL，first 可等于列长。失败不写输出。 */
COSMOS_API cosmos_status cosmos_v1_round_boolean_sources(
    cosmos_context *ctx, cosmos_handle report, uint64_t piece, uint64_t index, uint32_t side,
    uint64_t first, uint32_t count, uint32_t *out);

/*
 * 适用于单批并集和双批布尔的来源报告。
 * 需一个空闲槽，成功移交同次合成的代数区域，报告和借出的标量失效。
 * 失败保留报告。预取消时仍可读取、移交或释放报告。
 */
COSMOS_API cosmos_status cosmos_v1_take_round_region(
    cosmos_context *ctx, cosmos_handle report, cosmos_handle *out);

/*
 * 两批普通交及面外的曲段和孤点来源。输入共享、校验顺序同 round_intersection_all。
 * COSMOS_KIND_ROUND_INTERSECTION_TRACE 的 shape 给出整体最高维度、共同面积的 walks、
 * 余曲数 edges 和孤点数 points。纯面积与空交均无余部，须读取 dimension 区分。
 * 按 COSMOS_DIM_CURVE 或 COSMOS_DIM_POINT 各自从零读行。曲段坐标及载体同 round_trace_span。
 * 孤点行 kind 为 COSMOS_ROUND_POINT，仅 coordinates 的前两项 x、y 有效，其余清零。
 * 标量仅在报告释放或移交前有效。每行的左右原号表分别非空、严格递增。
 * 曲段只记录覆盖整个开部的原号，孤点记录包含该点的全部原号。
 */
typedef struct cosmos_round_contact {
    cosmos_scalar coordinates[4], carrier[3];
    uint64_t left_count, right_count;
    uint32_t kind, reserved;
} cosmos_round_contact;

COSMOS_API cosmos_status cosmos_v1_trace_round_intersection(
    cosmos_context *ctx, const cosmos_round_support *left, uint32_t left_count,
    const cosmos_round_support *right, uint32_t right_count, cosmos_handle *out);
COSMOS_API cosmos_status cosmos_v1_round_contact(
    cosmos_context *ctx, cosmos_handle report, cosmos_dimension dimension, uint64_t index, cosmos_round_contact *out);
/* 左右侧选择、列内范围、空读与批读上限同 round_boolean_sources。 */
COSMOS_API cosmos_status cosmos_v1_round_contact_sources(
    cosmos_context *ctx, cosmos_handle report, cosmos_dimension dimension, uint64_t index, uint32_t side,
    uint64_t first, uint32_t count, uint32_t *out);
/* 另需一个空槽。消耗报告并取得 COSMOS_KIND_ALGEBRAIC_INTERSECTION，供 SET 或 take_parts 使用。
 * 已请求取消时仍可读取、移交和释放。失败保留报告与输出。 */
COSMOS_API cosmos_status cosmos_v1_take_round_intersection(
    cosmos_context *ctx, cosmos_handle report, cosmos_handle *out);

typedef struct cosmos_polygon {
    const cosmos_point *points;
    const cosmos_contour *rings;
    uint32_t point_count, ring_count;
} cosmos_polygon;
typedef struct cosmos_mesh_info {
    uint64_t vertices, edges, triangles, material_triangles;
    int32_t dimension;
    uint32_t reserved;
} cosmos_mesh_info;

enum { COSMOS_MESH_VERTICES = 0, COSMOS_MESH_EDGES = 1, COSMOS_MESH_TRIANGLES = 2 };
enum { COSMOS_CONVEX_REGULAR = 0, COSMOS_CONVEX_ORDINARY = 1 };

/*
 * 每个多边形由隐式闭合的 P0 外环及严格内孔组成；原环按序分割点表，首环为外环。
 * 两计数均为零表示 Minkowski 空操作数，此时仍检查另一个操作数。两侧只读片可共享。
 * 集合和的生成端点可超出 P0 到每轴 ±2 m，交点保留真有理数。
 * 网格 dimension 为 -1（空）、0（点）、1（链）、2（面）。
 * VERTICES: 两带符号整纳米坐标，按 int64_t 的位模式交付。
 * EDGES: 两端点、左右三角号、原环号、原环边号、材料在左标志和原向反转标志。
 * TRIANGLES: 逆时针三顶点、三个边号、三个邻三角号、邻居对应的三条边序号、材料标志。
 * 缺省字段、外侧邻居和无原约束用 COSMOS_ABSENT。尺寸及标志由实际冻结载荷给出。
 * convex_inset 的普通模式保留真实点和闭线段。两模式均可交付有效空句柄。
 * 低维凸内缩按 exact_point 或 exact_edge 读取真值，紧凑闭线段的载体定位符为空。
 */
COSMOS_API cosmos_status cosmos_v1_delaunay(cosmos_context *ctx, cosmos_handle sites, cosmos_handle *out);
COSMOS_API cosmos_status cosmos_v1_constrained_delaunay(cosmos_context *ctx, cosmos_polygon polygon, cosmos_handle *out);
COSMOS_API cosmos_status cosmos_v1_mesh_info(cosmos_context *ctx, cosmos_handle mesh, cosmos_mesh_info *out);
COSMOS_API cosmos_status cosmos_v1_mesh_rows(
    cosmos_context *ctx, cosmos_handle mesh, uint32_t table, uint64_t first, uint32_t count, cosmos_topology_row *out);
COSMOS_API cosmos_status cosmos_v1_minkowski(
    cosmos_context *ctx, cosmos_polygon left, cosmos_polygon right, cosmos_handle *out);
COSMOS_API cosmos_status cosmos_v1_convex_offset(
    cosmos_context *ctx, const cosmos_point *vertices, uint32_t count, uint32_t radius, cosmos_handle *out);
COSMOS_API cosmos_status cosmos_v1_convex_inset(
    cosmos_context *ctx, const cosmos_point *vertices, uint32_t count, uint32_t radius, uint32_t mode, cosmos_handle *out);

typedef struct cosmos_wire_info {
    uint64_t sources, contours;
} cosmos_wire_info;

/* 普通线集来源与轮廓数量，以及指定线网节点的出半边数量。 */
COSMOS_API cosmos_status cosmos_v1_wire_info(cosmos_context *ctx, cosmos_handle wire, cosmos_wire_info *out);
COSMOS_API cosmos_status cosmos_v1_out_degree(cosmos_context *ctx, cosmos_handle network, uint64_t point, uint64_t *out);

#endif
