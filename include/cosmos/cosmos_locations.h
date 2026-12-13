#ifndef COSMOS_LOCATIONS_H
#define COSMOS_LOCATIONS_H

/* 通过 cosmos.h 引入。以下分量号仅属于同一份报告。编号从零开始，
 * 补集编号 0 表示无界外部，正数表示孔。不能与其他报告或其他分量表的编号混用。 */
typedef struct cosmos_location_summary {
    uint64_t points, pieces, interiors, closed, holes;
} cosmos_location_summary;

typedef struct cosmos_location_piece {
    uint64_t interior, closed, complement;
} cosmos_location_piece;

typedef struct cosmos_component_location {
    cosmos_location location;
    uint8_t reserved[7];
    uint64_t interior, closed, complement, piece_count;
} cosmos_component_location;

/* 普通或代数区域。count 至多 COSMOS_MAX_POINTS。点数组同期只读，空数组可 NULL。
 * 成功返回自持的 COSMOS_KIND_LOCATION_REPORT，原区域和点数组均可释放。
 * 空批仍提供区域的分量和逐片归属。shape 只标识报告种类，计数用 location_summary。
 * 构造与读取失败均保持输出。读取无需空槽，预取消时仍可用。 */
COSMOS_API cosmos_status cosmos_v1_locate_components(
    cosmos_context *ctx, cosmos_handle region, const cosmos_point *points, uint32_t count, cosmos_handle *out);
/* 下列四个读取入口也支持 COSMOS_KIND_ROUND_BOUNDARY_REPORT。此时点表
 * 依次为各项的起点和终点，项 i 对应点号 2i、2i+1。 */
COSMOS_API cosmos_status cosmos_v1_location_summary(
    cosmos_context *ctx, cosmos_handle report, cosmos_location_summary *out);
/* 逐片读左侧开材料、所属闭材料及右侧补集编号。片号沿用输入区域的规范边序。
 * 此入口也接受 COSMOS_KIND_WIRE_VISIT_REPORT。 */
COSMOS_API cosmos_status cosmos_v1_location_piece(
    cosmos_context *ctx, cosmos_handle report, uint64_t piece, cosmos_location_piece *out);
/* 点号按原数组顺序，保留重复点。无对应编号时填 COSMOS_ABSENT。
 * 内部给 interior 和 closed，外部给 complement。边界给 closed 和全部命中片数，
 * 其余位置 piece_count 为 0。仅一点相接的开分量可具有同一闭材料号。 */
COSMOS_API cosmos_status cosmos_v1_component_location(
    cosmos_context *ctx, cosmos_handle report, uint64_t point, cosmos_component_location *out);
/* 取指定点命中片号中从 first 起的连续 count 项，严格递增且无重复。
 * 每批至多 COSMOS_MAX_GRID_BATCH。非边界点按空列处理。空读仍核实点号与起点。
 * 非空输出是单一分配内的独占连续数组。越界返回 COSMOS_RANGE。 */
COSMOS_API cosmos_status cosmos_v1_location_hits(
    cosmos_context *ctx, cosmos_handle report, uint64_t point, uint64_t first, uint32_t count, uint32_t *out);

/* 用本次定位的点选区。传原区域，不接受其他定位报告的局部编号。 */
typedef uint32_t cosmos_region_selection;
enum {
    COSMOS_SELECT_INTERIORS = 0, /* 严格内点所在开材料分量的闭包之并 */
    COSMOS_SELECT_CLOSED = 1,    /* 内点或边界点所在闭材料分量之并 */
    COSMOS_SELECT_HOLES = 2,     /* 指定孔的闭包之并，排除孔中材料岛的内部 */
    COSMOS_FILL_HOLES = 3,       /* 保留原材料并填入指定孔 */
    COSMOS_FILL_ALL_HOLES = 4    /* 填入所有有界补集，要求 count 为零 */
};

/* 普通或代数区域，同坐标系点数组只读，最多 COSMOS_MAX_POINTS 项，空数组可 NULL。
 * 取孔和指定填孔要求每个点严格落在有界孔内。无界外部不能选取。
 * 重复命中同一分量只计一次。空提取返回空集，空的指定填孔保留原集合。
 * 任一位置不适用、模式无效或全填时带点返回 COSMOS_BAD_ARGUMENT。
 * 成功交付独立代数区域，含空结果均须 release。任何失败保持输出与原区域。 */
COSMOS_API cosmos_status cosmos_v1_select_region_at_points(
    cosmos_context *ctx, cosmos_handle region, cosmos_region_selection mode,
    const cosmos_point *points, uint32_t count, cosmos_handle *out);

#include "cosmos_wire_visits.h"

#endif
