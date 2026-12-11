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
 * 半纳米半径。零直径为空，正直径零长中心段为盘。圆端入口的中心支撑限于直段。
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
