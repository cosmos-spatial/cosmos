#include "cosmos.h"
#include <math.h>
#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

_Static_assert(sizeof(cosmos_scalar) == 24 && offsetof(cosmos_scalar, field) == 20, "cosmos_scalar");
_Static_assert(sizeof(cosmos_distance_pair) == 48, "cosmos_distance_pair");
_Static_assert(sizeof(cosmos_grid_row) == 104 && sizeof(cosmos_display_edge) == 64, "projection");

#define CHECK(condition) do { \
    if (!(condition)) { \
        fprintf(stderr, "views.c:%d: %s\n", __LINE__, #condition); \
        exit(1); \
    } \
} while (0)
#define STATUS(call, expected) do { \
    cosmos_status actual = (call); \
    if (actual != (expected)) { \
        fprintf(stderr, "views.c:%d: %s returned %u, expected %u\n", \
            __LINE__, #call, actual, (unsigned)(expected)); \
        exit(1); \
    } \
} while (0)
#define OK(call) STATUS(call, COSMOS_OK)

static cosmos_handle rectangle(cosmos_context *ctx, int x, int y, int u, int v) {
    cosmos_handle out;
    OK(cosmos_v1_rectangle(ctx, (cosmos_point){x, y}, (cosmos_point){u, v}, &out));
    return out;
}

static cosmos_handle line(cosmos_context *ctx) {
    const cosmos_fragment edge = {{0, 1}, {2, 1}, {0, 0}, COSMOS_SEGMENT};
    cosmos_handle out;
    OK(cosmos_v1_wire(ctx, &edge, 1, &(cosmos_exact_contour){0, 1, COSMOS_CONTOUR_OPEN}, 1, &out));
    return out;
}

static cosmos_handle circle(cosmos_context *ctx) {
    const cosmos_fragment edges[2] = {
        {{2, 0}, {-2, 0}, {0, 0}, COSMOS_ARC_CCW},
        {{-2, 0}, {2, 0}, {0, 0}, COSMOS_ARC_CCW}
    };
    cosmos_handle out;
    OK(cosmos_v1_wire(ctx, edges, 2, &(cosmos_exact_contour){0, 2, COSMOS_CONTOUR_CLOSED}, 1, &out));
    return out;
}

static void rational(cosmos_context *ctx, cosmos_scalar value, uint32_t term, uint32_t index,
    int32_t numerator, uint32_t denominator) {
    cosmos_rational size;
    OK(cosmos_v1_scalar_words(ctx, value, term, index, NULL, 0, &size));
    if (size.denominator_words != 1 || size.numerator_words != (numerator == 0 ? 0u : 1u)) {
        fprintf(stderr, "term=%u index=%u sign=%d numerator_words=%u denominator_words=%u\n",
            term, index, size.sign, size.numerator_words, size.denominator_words);
    }
    CHECK(size.denominator_words == 1 && size.numerator_words == (numerator == 0 ? 0u : 1u));
    CHECK(size.sign == (numerator == 0 ? 0 : numerator > 0 ? 1 : -1));
    uint32_t words[2] = {77, 77};
    OK(cosmos_v1_scalar_words(ctx, value, term, index, words, 2, &size));
    CHECK(words[size.numerator_words] == denominator);
    if (numerator != 0) CHECK(words[0] == (uint32_t)abs(numerator));
}

static double small_term(cosmos_context *ctx, cosmos_scalar scalar, uint32_t term, uint32_t item) {
    uint32_t words[8];
    cosmos_rational size;
    OK(cosmos_v1_scalar_words(ctx, scalar, term, item, words, 8, &size));
    CHECK(size.sign >= -1 && size.sign <= 1 && size.denominator_words != 0);
    double numerator = 0.0, denominator = 0.0;
    const uint32_t total = size.numerator_words + size.denominator_words;
    for (uint32_t i = size.numerator_words; i != 0; --i) {
        numerator = numerator * 4294967296.0 + words[i - 1];
    }
    for (uint32_t i = total; i != size.numerator_words; --i) {
        denominator = denominator * 4294967296.0 + words[i - 1];
    }
    CHECK(denominator > 0.0);
    return size.sign * numerator / denominator;
}

/* 实际发布允许相关根，常量 1 可以由非零掩码系数表示。读真实根和全部系数。 */
static double general_coordinate(cosmos_context *ctx, cosmos_scalar scalar, uint32_t count) {
    CHECK(count > 0 && count <= 4);
    double roots[4];
    double sums[4] = {0};
    for (uint32_t i = 0; i < count; ++i) {
        roots[i] = sqrt(small_term(ctx, scalar, COSMOS_SOURCE_ROOT, i));
        CHECK(roots[i] > 0.0);
    }
    for (uint32_t mask = 0; mask < (1u << count); ++mask) {
        double product = 1.0;
        for (uint32_t root = 0; root < count; ++root)
            if (mask & (1u << root)) product *= roots[root];
        for (uint32_t part = 0; part < 4; ++part)
            sums[part] += small_term(ctx, scalar, part, mask) * product;
    }
    CHECK(sums[COSMOS_DENOMINATOR] > 0.0);
    const double radical = sums[COSMOS_WEIGHT] == 0.0 ? 0.0 : sums[COSMOS_WEIGHT] * sqrt(sums[COSMOS_RADICAND]);
    return (sums[COSMOS_CONSTANT] + radical) / sums[COSMOS_DENOMINATOR];
}

static void algebraic_intersection(cosmos_context *ctx) {
    cosmos_handle arc = circle(ctx);
    cosmos_handle segment = line(ctx);
    cosmos_exact_edge edge;
    OK(cosmos_v1_exact_edge(ctx, segment, 0, &edge));
    const double offset = small_term(ctx, edge.carrier[2], COSMOS_CONSTANT, 0);
    CHECK(offset < 0.0 && small_term(ctx, edge.carrier[1], COSMOS_CONSTANT, 0) == -offset);
    cosmos_handle report, parts[3], distance;
    OK(cosmos_v1_intersection_all(ctx, arc, segment, &report));
    cosmos_shape header;
    OK(cosmos_v1_shape(ctx, report, &header));
    CHECK(header.kind == COSMOS_KIND_WIRE_INTERSECTION && header.dimension == 0 && header.points == 1);
    OK(cosmos_v1_take_parts(ctx, report, parts));
    CHECK(parts[0] == 0 && parts[1] != 0 && parts[2] != 0);
    STATUS(cosmos_v1_release(ctx, report), COSMOS_BAD_HANDLE);
    OK(cosmos_v1_release(ctx, arc));
    cosmos_scalar at[2];
    OK(cosmos_v1_exact_point(ctx, parts[2], 0, at));
    cosmos_scalar_info info;
    OK(cosmos_v1_scalar_info(ctx, at[0], &info));
    CHECK(info.form == COSMOS_SCALAR_QUADRATIC && info.branch == 1);
    rational(ctx, at[0], COSMOS_CONSTANT, 0, 0, 1);
    rational(ctx, at[0], COSMOS_RADICAND, 0, 3, 1);
    rational(ctx, at[1], COSMOS_CONSTANT, 0, 1, 1);
    cosmos_rational unchanged = {77, 77, 77};
    uint32_t short_buffer = 88;
    STATUS(cosmos_v1_scalar_words(ctx, at[0], COSMOS_RADICAND, 0, &short_buffer, 1, &unchanged), COSMOS_RANGE);
    CHECK(short_buffer == 88 && unchanged.sign == 77 && unchanged.numerator_words == 77);
    OK(cosmos_v1_distance_at(ctx, parts[2], 0, segment, COSMOS_ABSENT, &distance));
    int32_t order = 99;
    OK(cosmos_v1_compare_distance(ctx, distance, 0, &order));
    CHECK(order == 0);
    OK(cosmos_v1_release(ctx, segment));
    cosmos_handle grid;
    OK(cosmos_v1_export_grid(ctx, parts[2], (cosmos_grid){0, 0, 1, 0}, &grid));
    OK(cosmos_v1_release(ctx, parts[2]));
    STATUS(cosmos_v1_scalar_info(ctx, at[0], &info), COSMOS_BAD_HANDLE);
    cosmos_grid_row row;
    OK(cosmos_v1_grid_rows(ctx, grid, COSMOS_GRID_TABLE_POINTS, 0, 1, &row));
    CHECK(row.values[0] == 2 && row.values[1] == 1 && row.values[4] == 0 && row.values[5] == 0);

    cosmos_distance_pair pair;
    OK(cosmos_v1_distance_pair(ctx, distance, &pair));
    for (int i = 0; i < 5; ++i)
        CHECK(pair.roots[i][0] < pair.nodes && pair.roots[i][1] < pair.nodes);
    uint32_t square_roots = 0;
    for (uint32_t index = 0; index < pair.nodes; ++index) {
        cosmos_distance_node node;
        OK(cosmos_v1_distance_node(ctx, distance, index, &node));
        if (node.kind == COSMOS_NODE_RATIONAL) {
            CHECK(node.left == UINT32_MAX && node.right == UINT32_MAX);
            OK(cosmos_v1_scalar_words(ctx, node.coefficient, COSMOS_CONSTANT, 0, NULL, 0, &unchanged));
            CHECK(unchanged.denominator_words > 0);
        } else {
            CHECK(node.left < index);
            if (node.kind == COSMOS_NODE_SQRT) {
                CHECK(node.right == UINT32_MAX);
                ++square_roots;
            } else {
                CHECK(node.right < index);
            }
        }
    }
    CHECK(square_roots != 0);
    cosmos_display_pair drawing;
    OK(cosmos_v1_display_pair(ctx, distance, &drawing));
    CHECK(drawing.squared_distance == 0.0 && drawing.left[1] == 1.0 && drawing.right[1] == 1.0);
    CHECK(fabs(drawing.left[0] - sqrt(3.0)) < 1e-12 && fabs(drawing.right[0] - sqrt(3.0)) < 1e-12);
    puts("普通孤交的 sqrt(3) 精确项、再量测、见证表达式、显示和网格通过");
}

static void inset_and_transfer(void) {
    cosmos_context *ctx;
    OK(cosmos_v1_open(&ctx));
    cosmos_handle square = rectangle(ctx, 0, 0, 2, 2);
    cosmos_handle report, regular, point, distance;
    OK(cosmos_v1_inset_all(ctx, square, 1, &report));
    OK(cosmos_v1_inset(ctx, square, 1, &regular));
    OK(cosmos_v1_release(ctx, square));
    OK(cosmos_v1_point(ctx, (cosmos_point){1, 1}, &point));
    OK(cosmos_v1_distance(ctx, report, point, &distance));
    int32_t order = 99;
    OK(cosmos_v1_compare_distance(ctx, distance, 0, &order));
    CHECK(order == 0);
    OK(cosmos_v1_release(ctx, distance));
    distance = 99;
    OK(cosmos_v1_distance(ctx, regular, point, &distance));
    CHECK(distance == 0);

    /* 保留两个空槽，三维移交必须原子失败。释放一个槽后，同一报告可立即重试。 */
    cosmos_handle last = 0;
    for (uint32_t i = 0; i < COSMOS_MAX_OBJECTS - 5; ++i)
        OK(cosmos_v1_point(ctx, (cosmos_point){0, 0}, &last));
    cosmos_handle parts[3] = {77, 88, 99};
    STATUS(cosmos_v1_take_parts(ctx, report, parts), COSMOS_LIMIT);
    CHECK(parts[0] == 77 && parts[1] == 88 && parts[2] == 99);
    cosmos_shape shape;
    OK(cosmos_v1_shape(ctx, report, &shape));
    CHECK(shape.kind == COSMOS_KIND_INSET && shape.dimension == 0);
    OK(cosmos_v1_release(ctx, last));
    OK(cosmos_v1_take_parts(ctx, report, parts));
    for (int i = 0; i < 3; ++i) CHECK(parts[i] != 0);
    STATUS(cosmos_v1_shape(ctx, report, &shape), COSMOS_BAD_HANDLE);
    OK(cosmos_v1_shape(ctx, parts[0], &shape));
    CHECK(shape.kind == COSMOS_KIND_ALGEBRAIC_REGION && shape.dimension == -1);
    OK(cosmos_v1_shape(ctx, parts[2], &shape));
    CHECK(shape.kind == COSMOS_KIND_EROSION_POINTS && shape.dimension == 0 && shape.points == 1);
    cosmos_scalar coordinates[2];
    cosmos_scalar_info info;
    OK(cosmos_v1_exact_point(ctx, parts[2], 0, coordinates));
    OK(cosmos_v1_scalar_info(ctx, coordinates[0], &info));
    CHECK(info.form == COSMOS_SCALAR_GENERAL);
    CHECK(fabs(general_coordinate(ctx, coordinates[0], info.source_roots) - 1.0) < 1e-12);
    OK(cosmos_v1_release(ctx, regular));
    OK(cosmos_v1_distance_at(ctx, parts[2], 0, point, COSMOS_ABSENT, &distance));
    OK(cosmos_v1_compare_distance(ctx, distance, 0, &order));
    CHECK(order == 0);
    OK(cosmos_v1_close(ctx));
    puts("完整内缩与正则空的区别、失败后父对象保留及无复制分维移交通过");
}

static void area_shape(cosmos_context *ctx) {
    cosmos_handle a = rectangle(ctx, 0, 0, 4, 4);
    cosmos_handle b = rectangle(ctx, 2, 1, 5, 3);
    cosmos_handle report, parts[3];
    OK(cosmos_v1_intersection_all(ctx, a, b, &report));
    cosmos_shape whole, area;
    OK(cosmos_v1_shape(ctx, report, &whole));
    CHECK(whole.kind == COSMOS_KIND_REGION_INTERSECTION && whole.dimension == 2);
    CHECK(whole.walks == 1 && whole.components == 2);
    OK(cosmos_v1_take_parts(ctx, report, parts));
    OK(cosmos_v1_shape(ctx, parts[0], &area));
    CHECK(area.kind == COSMOS_KIND_REGION && area.dimension == 2);
    CHECK(whole.walks == area.walks && whole.components == area.components);
    CHECK(whole.edges == area.edges && whole.points == area.points);
    OK(cosmos_v1_release(ctx, a));
    OK(cosmos_v1_release(ctx, b));
    for (size_t i = 0; i < 3; ++i) OK(cosmos_v1_release(ctx, parts[i]));
    puts("普通面积交拆分前后的游走及分量计数一致");
}

static void grid_tables(cosmos_context *ctx) {
    cosmos_handle outer = rectangle(ctx, 0, 0, 8, 8);
    cosmos_handle hole = rectangle(ctx, 2, 2, 4, 4);
    cosmos_handle material, grid, algebraic, second, wire_grid;
    OK(cosmos_v1_difference(ctx, outer, hole, &material));
    OK(cosmos_v1_export_grid(ctx, material, (cosmos_grid){0, 0, 1, 0}, &grid));
    OK(cosmos_v1_offset(ctx, outer, 1, &algebraic));
    OK(cosmos_v1_export_grid(ctx, algebraic, (cosmos_grid){0, 0, 1, 0}, &second));
    cosmos_display_edge projected;
    OK(cosmos_v1_display_edges(ctx, algebraic, 0, 1, &projected));
    CHECK(isfinite(projected.coordinates[0][0]) && isfinite(projected.coordinates[0][1]));
    cosmos_handle wire = line(ctx);
    OK(cosmos_v1_export_grid(ctx, wire, (cosmos_grid){0, 0, 1, 0}, &wire_grid));
    OK(cosmos_v1_release(ctx, wire));
    cosmos_grid_info info;
    cosmos_grid_row row[2];
    OK(cosmos_v1_grid_info(ctx, grid, &info));
    CHECK(info.flags == 1 && info.counts[2] == 2 && info.counts[3] == 3 && info.counts[4] > 0);
    OK(cosmos_v1_grid_rows(ctx, grid, COSMOS_GRID_TABLE_WALKS, 0, 1, row));
    CHECK(row[0].values[0] < info.counts[1] && row[0].values[1] == 4);
    uint32_t holes = 0;
    for (uint64_t i = 0; i < info.counts[3]; ++i) {
        OK(cosmos_v1_grid_rows(ctx, grid, COSMOS_GRID_TABLE_COMPONENTS, i, 1, row));
        holes += row[0].values[0] == 2;
        uint64_t start = row[0].values[1];
        OK(cosmos_v1_grid_rows(ctx, grid, COSMOS_GRID_TABLE_MEMBERS, start, 1, row));
    }
    CHECK(holes == 1);
    memset(row, 0x55, sizeof row);
    cosmos_grid_row untouched[2];
    memcpy(untouched, row, sizeof row);
    STATUS(cosmos_v1_grid_rows(ctx, grid, COSMOS_GRID_TABLE_POINTS, info.counts[0] - 1, 2, row), COSMOS_RANGE);
    CHECK(memcmp(row, untouched, sizeof row) == 0);
    OK(cosmos_v1_grid_rows(ctx, second, COSMOS_GRID_TABLE_POINTS, 0, 1, row));
    CHECK(row[0].values[4] == 1 && row[0].values[5] == 0);

    OK(cosmos_v1_grid_info(ctx, wire_grid, &info));
    CHECK(info.flags == 0 && info.counts[5] == 1 && info.counts[6] == 1 && info.counts[7] == 1);
    OK(cosmos_v1_grid_rows(ctx, wire_grid, COSMOS_GRID_TABLE_EDGES, 0, 1, row));
    CHECK(row[0].values[7] == COSMOS_ABSENT && row[0].values[11] == 0 && row[0].values[12] == 1);
    OK(cosmos_v1_grid_rows(ctx, wire_grid, COSMOS_GRID_TABLE_SOURCES, 0, 1, row));
    CHECK(row[0].values[0] == 0 && row[0].values[1] == 0 && row[0].values[3] == COSMOS_ABSENT);
    OK(cosmos_v1_grid_rows(ctx, wire_grid, COSMOS_GRID_TABLE_SUBINTERVALS, 0, 1, row));
    CHECK(row[0].values[0] == 0 && row[0].values[4] == 0 && row[0].values[5] == 1);
    uint64_t end = row[0].values[2];
    OK(cosmos_v1_grid_rows(ctx, wire_grid, COSMOS_GRID_TABLE_POINTS, end, 1, row));
    CHECK(row[0].values[4] == 2 && row[0].values[5] == 0 && row[0].values[6] == 0);
    OK(cosmos_v1_grid_rows(ctx, wire_grid, COSMOS_GRID_TABLE_CLAIMS, 0, 1, row));
    CHECK(row[0].values[0] == 0 && row[0].values[1] == 0);
    puts("网格八表、孔、三种点来源、编号零与缺省区分及失败不改批输出通过");
}

static cosmos_rational number(uint32_t *words, uint32_t *used, uint64_t n, uint64_t d) {
    cosmos_rational result = {n == 0 ? 0 : 1, 0, 0};
    while (n != 0) {
        words[(*used)++] = (uint32_t)n;
        ++result.numerator_words;
        n >>= 32;
    }
    while (d != 0) {
        words[(*used)++] = (uint32_t)d;
        ++result.denominator_words;
        d >>= 32;
    }
    return result;
}

static cosmos_rational power_of_two(uint32_t *words, uint32_t *used, int exponent, int32_t sign) {
    const uint32_t bit = (uint32_t)abs(exponent);
    const uint32_t count = bit / 32 + 1;
    const uint32_t numerator = exponent < 0 ? 1 : count;
    const uint32_t denominator = exponent < 0 ? count : 1;
    memset(words + *used, 0, (count + 1) * sizeof *words);
    if (exponent < 0) {
        words[*used] = 1;
        words[*used + count] = UINT32_C(1) << (bit % 32);
    } else {
        words[*used + count - 1] = UINT32_C(1) << (bit % 32);
        words[*used + count] = 1;
    }
    *used += count + 1;
    return (cosmos_rational){sign, numerator, denominator};
}

static void display_unrepresentable_pair(cosmos_context *ctx) {
    uint32_t words[160];
    uint32_t used = 0;
    cosmos_exact_fragment segment = {0};
    segment.carrier[0] = number(words, &used, 1, 1);
    segment.carrier[1] = power_of_two(words, &used, 520, 1);
    segment.carrier[2] = number(words, &used, 0, 1);
    segment.start[0] = power_of_two(words, &used, 0, -1);
    segment.start[1] = power_of_two(words, &used, -520, 1);
    segment.end[0] = number(words, &used, 1, 1);
    segment.end[1] = power_of_two(words, &used, -520, -1);
    cosmos_handle wire, circle, distance;
    OK(cosmos_v1_wire_exact(ctx, &segment, 1, &(cosmos_exact_contour){0, 1, COSMOS_CONTOUR_OPEN},
        1, words, used, &wire));

    used = 0;
    cosmos_exact_fragment halves[2] = {0};
    for (int32_t index = 0; index < 2; ++index) {
        const int32_t sign = index == 0 ? 1 : -1;
        cosmos_exact_fragment *arc = &halves[index];
        arc->kind = COSMOS_ARC_CCW;
        arc->carrier[0] = number(words, &used, 0, 1);
        arc->carrier[1] = number(words, &used, 0, 1);
        arc->carrier[2] = power_of_two(words, &used, -400, 1);
        arc->start[0] = power_of_two(words, &used, -200, sign);
        arc->start[1] = number(words, &used, 0, 1);
        arc->end[0] = power_of_two(words, &used, -200, -sign);
        arc->end[1] = number(words, &used, 0, 1);
    }
    OK(cosmos_v1_wire_exact(ctx, halves, 2, &(cosmos_exact_contour){0, 2, COSMOS_CONTOUR_CLOSED},
        1, words, used, &circle));
    OK(cosmos_v1_distance(ctx, wire, circle, &distance));
    OK(cosmos_v1_release(ctx, wire));
    OK(cosmos_v1_release(ctx, circle));
    int32_t order = 99;
    OK(cosmos_v1_compare_distance(ctx, distance, 0, &order));
    CHECK(order == 0);
    cosmos_display_pair output = {17.0, {19.0, 23.0}, {29.0, 31.0}};
    STATUS(cosmos_v1_display_pair(ctx, distance, &output), COSMOS_COORDINATE_OUT_OF_RANGE);
    CHECK(output.squared_distance == 17.0 && output.left[0] == 19.0 && output.left[1] == 23.0
        && output.right[0] == 29.0 && output.right[1] == 31.0);
    OK(cosmos_v1_release(ctx, distance));
    puts("高位宽真实距离图仍有精确零距，显示溢出保持原输出");
}

static void display_arcs(cosmos_context *ctx) {
    const uint64_t sum = UINT64_C(1000000000000000001);
    uint32_t words[48];
    uint32_t used = 0;
    cosmos_exact_fragment edge = {0};
    edge.carrier[0] = number(words, &used, 0, 1);
    edge.carrier[1] = number(words, &used, 0, 1);
    edge.carrier[2] = number(words, &used, 1, 1);
    edge.start[0] = number(words, &used, 1, 1);
    edge.start[1] = number(words, &used, 0, 1);
    edge.end[0] = number(words, &used, sum - 2, sum);
    edge.end[1] = number(words, &used, UINT64_C(2000000000), sum);
    cosmos_display_edge rendered[2];
    const uint32_t kinds[2] = {COSMOS_ARC_CCW, COSMOS_ARC_CW};
    for (uint32_t i = 0; i < 2; ++i) {
        edge.kind = kinds[i];
        cosmos_handle wire;
        OK(cosmos_v1_wire_exact(ctx, &edge, 1, &(cosmos_exact_contour){0, 1, COSMOS_CONTOUR_OPEN},
            1, words, used, &wire));
        OK(cosmos_v1_display_edges(ctx, wire, 0, 1, rendered));
        CHECK(rendered[0].sweep == (uint32_t)(i == 0 ? COSMOS_SWEEP_SHORT : COSMOS_SWEEP_LONG));
        CHECK(rendered[0].radius == 1.0);
        memset(rendered, 0x55, sizeof rendered);
        cosmos_display_edge untouched[2];
        memcpy(untouched, rendered, sizeof rendered);
        STATUS(cosmos_v1_display_edges(ctx, wire, 0, 2, rendered), COSMOS_RANGE);
        CHECK(memcmp(rendered, untouched, sizeof rendered) == 0);
        cosmos_exact_edge exact;
        OK(cosmos_v1_exact_edge(ctx, wire, 0, &exact));
        CHECK((exact.flags & COSMOS_EXACT_FULL_CIRCLE) == 0);
        rational(ctx, exact.carrier[2], COSMOS_CONSTANT, 0, 1, 1);
        OK(cosmos_v1_release(ctx, wire));
    }
    puts("解析近重合弧的真短、长扫掠与失败不改批输出通过");
}

int main(void) {
    cosmos_context *ctx;
    OK(cosmos_v1_open(&ctx));
    algebraic_intersection(ctx);
    area_shape(ctx);
    grid_tables(ctx);
    display_arcs(ctx);
    display_unrepresentable_pair(ctx);
    OK(cosmos_v1_close(ctx));
    inset_and_transfer();
    return 0;
}
