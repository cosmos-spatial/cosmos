#include "cosmos.h"
#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

_Static_assert(sizeof(cosmos_rational) == 12 && offsetof(cosmos_rational, denominator_words) == 8,
    "cosmos_rational");
_Static_assert(sizeof(cosmos_exact_fragment) == 88 && offsetof(cosmos_exact_fragment, kind) == 84,
    "cosmos_exact_fragment");
_Static_assert(sizeof(cosmos_exact_contour) == 12 && offsetof(cosmos_exact_contour, closure) == 8,
    "cosmos_exact_contour");

#define CHECK(condition) do { \
    if (!(condition)) { \
        fprintf(stderr, "exact.c:%d: %s\n", __LINE__, #condition); \
        exit(1); \
    } \
} while (0)
#define STATUS(call, expected) do { \
    cosmos_status actual = (call); \
    if (actual != (expected)) { \
        fprintf(stderr, "exact.c:%d: %s returned %u, expected %u\n", \
            __LINE__, #call, actual, (unsigned)(expected)); \
        exit(1); \
    } \
} while (0)
#define OK(call) STATUS(call, COSMOS_OK)

typedef struct word_buffer {
    uint32_t values[160];
    uint32_t count;
} word_buffer;

static cosmos_rational fraction(word_buffer *buffer, int32_t numerator, uint32_t denominator) {
    cosmos_rational value = {0, 0, 1};
    if (numerator != 0) {
        value.sign = numerator > 0 ? 1 : -1;
        value.numerator_words = 1;
        buffer->values[buffer->count++] = (uint32_t) (numerator > 0 ? numerator : -numerator);
    }
    buffer->values[buffer->count++] = denominator;
    return value;
}

static cosmos_rational wide_fraction(word_buffer *buffer, int32_t sign) {
    /* |n| = 2^608 + 1，d = 2^608。最高字及最低字同时参与精确比较。 */
    const uint32_t numerator[20] = { [0] = 1, [19] = 1 };
    const uint32_t denominator[20] = { [19] = 1 };
    memcpy(&buffer->values[buffer->count], numerator, sizeof numerator);
    buffer->count += 20;
    memcpy(&buffer->values[buffer->count], denominator, sizeof denominator);
    buffer->count += 20;
    return (cosmos_rational){sign, 20, 20};
}

static void compare(cosmos_context *ctx, cosmos_handle distance, uint64_t nm, int32_t expected) {
    int32_t order = 99;
    OK(cosmos_v1_compare_distance(ctx, distance, nm, &order));
    CHECK(order == expected);
}

static void gap(cosmos_context *ctx, cosmos_handle a, cosmos_handle b, uint64_t nm, int32_t expected) {
    cosmos_handle distance = 0;
    OK(cosmos_v1_distance(ctx, a, b, &distance));
    CHECK(distance != 0);
    compare(ctx, distance, nm, expected);
    OK(cosmos_v1_release(ctx, distance));
}

static cosmos_exact_fragment horizontal(word_buffer *words, int32_t y) {
    cosmos_exact_fragment line = {0};
    line.kind = COSMOS_SEGMENT;
    line.carrier[0] = fraction(words, 0, 1);
    line.carrier[1] = fraction(words, 1, 1);
    line.carrier[2] = fraction(words, -y, 1);
    line.start[0] = fraction(words, -1, 1);
    line.start[1] = fraction(words, y, 1);
    line.end[0] = fraction(words, 2, 1);
    line.end[1] = fraction(words, y, 1);
    return line;
}

static void semicircle(cosmos_context *ctx, cosmos_handle *region, cosmos_handle *wire) {
    word_buffer words = {0};
    cosmos_exact_fragment pieces[2] = {0};
    pieces[0].kind = COSMOS_ARC_CCW;
    pieces[0].carrier[0] = fraction(&words, 1, 2);
    pieces[0].carrier[1] = fraction(&words, 0, 1);
    pieces[0].carrier[2] = fraction(&words, 9, 4);
    pieces[0].start[0] = fraction(&words, 2, 1);
    pieces[0].start[1] = fraction(&words, 0, 1);
    pieces[0].end[0] = fraction(&words, -1, 1);
    pieces[0].end[1] = fraction(&words, 0, 1);
    pieces[1] = horizontal(&words, 0);
    const cosmos_exact_contour closed = {0, 2, COSMOS_CONTOUR_CLOSED};
    OK(cosmos_v1_region_exact(ctx, pieces, 2, &closed, 1, words.values, words.count, region));
    OK(cosmos_v1_wire_exact(ctx, pieces, 2, &closed, 1, words.values, words.count, wire));
    memset(&words, 0, sizeof words);
    memset(pieces, 0, sizeof pieces);
}

static void fractions_and_lifetime(cosmos_context *ctx) {
    cosmos_handle region, closed_wire, open_wire, rectangle, clipped, grid;
    semicircle(ctx, &region, &closed_wire);
    {
        word_buffer words = {0};
        const cosmos_exact_fragment line = horizontal(&words, 2);
        const cosmos_exact_contour open = {0, 1, COSMOS_CONTOUR_OPEN};
        OK(cosmos_v1_wire_exact(ctx, &line, 1, &open, 1, words.values, words.count, &open_wire));
        memset(&words, 0, sizeof words);
    }
    /* 弧顶 y=3/2，水平支撑 y=2，往返量测间距为 1/2 nm。 */
    gap(ctx, region, open_wire, 0, 1);
    gap(ctx, open_wire, region, 1, -1);
    gap(ctx, closed_wire, open_wire, 1, -1);
    gap(ctx, closed_wire, closed_wire, 0, 0);
    OK(cosmos_v1_rectangle(ctx, (cosmos_point){-2, 0}, (cosmos_point){4, 4}, &rectangle));
    OK(cosmos_v1_intersection(ctx, region, rectangle, &clipped));
    OK(cosmos_v1_release(ctx, rectangle));
    OK(cosmos_v1_release(ctx, region));
    OK(cosmos_v1_release(ctx, closed_wire));
    gap(ctx, clipped, open_wire, 0, 1);
    gap(ctx, clipped, open_wire, 1, -1);
    OK(cosmos_v1_export_grid(ctx, clipped, (cosmos_grid){0, 0, 1, 0}, &grid));
    OK(cosmos_v1_release(ctx, clipped));
    OK(cosmos_v1_release(ctx, open_wire));
    cosmos_grid_counts counts;
    cosmos_grid_edge edges[2];
    OK(cosmos_v1_grid_size(ctx, grid, &counts));
    CHECK(counts.points == 2 && counts.edges == 2);
    OK(cosmos_v1_grid_edges(ctx, grid, 0, 2, edges));
    CHECK((edges[0].kind == COSMOS_ARC_CCW && edges[1].kind == COSMOS_SEGMENT)
        || (edges[1].kind == COSMOS_ARC_CCW && edges[0].kind == COSMOS_SEGMENT));
    OK(cosmos_v1_release(ctx, grid));
    puts("有理解析弧、开闭支撑、输入寿命、混合净距及布尔网格通过");
}

typedef enum vertical_position { ZERO, HALF, WIDE } vertical_position;

static cosmos_rational vertical_x(word_buffer *words, vertical_position position, int32_t sign) {
    switch (position) {
    case HALF: return fraction(words, sign, 2);
    case WIDE: return wide_fraction(words, sign);
    case ZERO: return fraction(words, 0, 1);
    }
    CHECK(0);
    return (cosmos_rational){0};
}

static cosmos_handle vertical(cosmos_context *ctx, vertical_position position) {
    word_buffer words = {0};
    cosmos_exact_fragment segment = {0};
    segment.carrier[0] = fraction(&words, 1, 1);
    segment.carrier[1] = fraction(&words, 0, 1);
    segment.carrier[2] = vertical_x(&words, position, -1);
    segment.start[0] = vertical_x(&words, position, 1);
    segment.start[1] = fraction(&words, 0, 1);
    segment.end[0] = vertical_x(&words, position, 1);
    segment.end[1] = fraction(&words, 1, 1);
    const cosmos_exact_contour open = {0, 1, COSMOS_CONTOUR_OPEN};
    cosmos_handle wire;
    OK(cosmos_v1_wire_exact(ctx, &segment, 1, &open, 1, words.values, words.count, &wire));
    memset(&words, 0, sizeof words);
    return wire;
}

static void wide_distance(cosmos_context *ctx) {
    cosmos_handle zero = vertical(ctx, ZERO);
    cosmos_handle half = vertical(ctx, HALF);
    cosmos_handle wide = vertical(ctx, WIDE);
    gap(ctx, zero, half, 0, 1);
    gap(ctx, zero, half, 1, -1);
    OK(cosmos_v1_release(ctx, half));
    cosmos_handle distance = 0;
    OK(cosmos_v1_distance(ctx, wide, zero, &distance));
    CHECK(distance != 0);
    OK(cosmos_v1_release(ctx, zero));
    OK(cosmos_v1_release(ctx, wide));
    compare(ctx, distance, 1, 1);
    compare(ctx, distance, 2, -1);
    OK(cosmos_v1_release(ctx, distance));
    puts("半纳米直线、20 字幅值严格大于 1 nm、见证独立持有通过");
}

static void range_case(cosmos_context *ctx, const cosmos_exact_fragment *pieces, uint32_t count,
    const word_buffer *words, cosmos_status expected) {
    const cosmos_exact_contour closed = {0, count, COSMOS_CONTOUR_CLOSED};
    cosmos_handle out = 99;
    STATUS(cosmos_v1_region_exact(ctx, pieces, count, &closed, 1, words->values, words->count, &out), expected);
    if (expected == COSMOS_OK) {
        CHECK(out != 0);
        OK(cosmos_v1_release(ctx, out));
        out = 99;
    }
    CHECK(out == 99);
    STATUS(cosmos_v1_wire_exact(ctx, pieces, count, &closed, 1, words->values, words->count, &out), expected);
    if (expected == COSMOS_OK) {
        CHECK(out != 0);
        OK(cosmos_v1_release(ctx, out));
    } else {
        CHECK(out == 99);
    }
}

static void range_box(cosmos_context *ctx, int32_t left, int32_t right, uint32_t denominator,
    cosmos_status expected) {
    word_buffer words = {0};
    const int32_t x[4] = {left, right, right, left};
    const int32_t y[4] = {0, 0, 1, 1};
    cosmos_exact_fragment pieces[4] = {0};
    for (int i = 0; i < 4; ++i) {
        const int j = (i + 1) % 4;
        const int32_t vertical = i % 2;
        cosmos_exact_fragment *edge = &pieces[i];
        edge->kind = COSMOS_SEGMENT;
        edge->carrier[0] = fraction(&words, vertical, 1);
        edge->carrier[1] = fraction(&words, 1 - vertical, 1);
        edge->carrier[2] = vertical ? fraction(&words, -x[i], denominator) : fraction(&words, -y[i], 1);
        edge->start[0] = fraction(&words, x[i], denominator);
        edge->start[1] = fraction(&words, y[i], 1);
        edge->end[0] = fraction(&words, x[j], denominator);
        edge->end[1] = fraction(&words, y[j], 1);
    }
    range_case(ctx, pieces, 4, &words, expected);
}

static void coordinate_range(cosmos_context *ctx) {
    range_box(ctx, -1000000000, 1000000000, 1, COSMOS_OK);
    range_box(ctx, 1, 2000000001, 2, COSMOS_COORDINATE_OUT_OF_RANGE);
    range_box(ctx, -2000000001, -1, 2, COSMOS_COORDINATE_OUT_OF_RANGE);

    /* 两端点均在物理域内，短弧也向域内扫掠。只有圆心 x 越界 1/2 nm。 */
    word_buffer words = {0};
    cosmos_exact_fragment pieces[2] = {0};
    pieces[0].kind = COSMOS_ARC_CCW;
    pieces[0].carrier[0] = fraction(&words, 2000000001, 2);
    pieces[0].carrier[1] = fraction(&words, 0, 1);
    pieces[0].carrier[2] = fraction(&words, 1, 2);
    pieces[0].start[0] = fraction(&words, 1000000000, 1);
    pieces[0].start[1] = fraction(&words, 1, 2);
    pieces[0].end[0] = fraction(&words, 1000000000, 1);
    pieces[0].end[1] = fraction(&words, -1, 2);
    pieces[1].kind = COSMOS_SEGMENT;
    pieces[1].carrier[0] = fraction(&words, 1, 1);
    pieces[1].carrier[1] = fraction(&words, 0, 1);
    pieces[1].carrier[2] = fraction(&words, -1000000000, 1);
    pieces[1].start[0] = fraction(&words, 1000000000, 1);
    pieces[1].start[1] = fraction(&words, -1, 2);
    pieces[1].end[0] = fraction(&words, 1000000000, 1);
    pieces[1].end[1] = fraction(&words, 1, 2);
    range_case(ctx, pieces, 2, &words, COSMOS_COORDINATE_OUT_OF_RANGE);
    cosmos_handle out;
    const cosmos_exact_contour closed = {0, 2, COSMOS_CONTOUR_CLOSED};
    OK(cosmos_v1_from_curves(ctx, COSMOS_KIND_REGION, pieces, 2, &closed, 1, words.values, words.count, &out));
    cosmos_shape shape;
    OK(cosmos_v1_shape(ctx, out, &shape));
    CHECK(shape.edges == 2 && shape.walks == 1);
    OK(cosmos_v1_release(ctx, out));
    puts("有理坐标 ±1 m 闭界、界外半纳米、仅圆心越界和失败原输出通过");
}

static void analytic_carrier(cosmos_context *ctx) {
    /* 源端点在物理域内。圆心提示 (L,0) 经平台恢复为 (L+1/2,1/2)。 */
    word_buffer words = {0};
    cosmos_exact_fragment arc = {0};
    arc.kind = COSMOS_ARC_CW;
    arc.carrier[0] = fraction(&words, 2000000001, 2);
    arc.carrier[1] = fraction(&words, 1, 2);
    arc.carrier[2] = fraction(&words, 5, 2);
    const uint32_t start_x = words.count;
    arc.start[0] = fraction(&words, 999999999, 1);
    arc.start[1] = fraction(&words, 1, 1);
    arc.end[0] = fraction(&words, 1000000000, 1);
    arc.end[1] = fraction(&words, 2, 1);
    const cosmos_exact_contour open = {0, 1, COSMOS_CONTOUR_OPEN};
    cosmos_handle out = 99;
    STATUS(cosmos_v1_wire_exact(ctx, &arc, 1, &open, 1, words.values, words.count, &out),
        COSMOS_COORDINATE_OUT_OF_RANGE);
    CHECK(out == 99);
    STATUS(cosmos_v1_from_curves(ctx, COSMOS_KIND_POINT, &arc, 1, &open, 1, words.values, words.count, &out),
        COSMOS_BAD_ARGUMENT);
    CHECK(out == 99);
    OK(cosmos_v1_from_curves(ctx, COSMOS_KIND_WIRE, &arc, 1, &open, 1, words.values, words.count, &out));
    cosmos_display_edge preview;
    OK(cosmos_v1_display_edges(ctx, out, 0, 1, &preview));
    CHECK(preview.center[0] == 1000000000.5 && preview.center[1] == 0.5);
    cosmos_handle grid;
    OK(cosmos_v1_export_grid(ctx, out, (cosmos_grid){0, 0, 1, 0}, &grid));
    cosmos_grid_info sizes;
    OK(cosmos_v1_grid_info(ctx, grid, &sizes));
    CHECK(sizes.counts[COSMOS_GRID_TABLE_EDGES] == 1 && sizes.counts[COSMOS_GRID_TABLE_SOURCES] == 1);
    OK(cosmos_v1_release(ctx, grid));
    OK(cosmos_v1_release(ctx, out));
    out = 99;
    words.values[start_x] = 1000000001;
    STATUS(cosmos_v1_from_curves(ctx, COSMOS_KIND_WIRE, &arc, 1, &open, 1, words.values, words.count, &out),
        COSMOS_COORDINATE_OUT_OF_RANGE);
    CHECK(out == 99);
    puts("曲线发布保留越过端点域的解析圆心，混合轮廓通过，越界端点和旧入口失败原输出通过");
}

static void failures(cosmos_context *ctx) {
    word_buffer words = {0};
    cosmos_exact_fragment line = horizontal(&words, 2);
    cosmos_exact_contour contour = {0, 1, COSMOS_CONTOUR_OPEN};
    cosmos_handle out = 99;
    STATUS(cosmos_v1_region_exact(ctx, &line, 1, &contour, 1, words.values, words.count, &out),
        COSMOS_BAD_ARGUMENT);
    CHECK(out == 99);
    STATUS(cosmos_v1_wire_exact(ctx, &line, 1, &contour, 1, words.values, words.count - 1, &out),
        COSMOS_BAD_ARGUMENT);
    CHECK(out == 99);
    STATUS(cosmos_v1_wire_exact(ctx, &line, 1, &contour, 1, words.values, words.count + 1, &out),
        COSMOS_BAD_ARGUMENT);
    CHECK(out == 99);
    STATUS(cosmos_v1_wire_exact(ctx, &line, 1, &contour, 1, (const uint32_t *)&line, words.count, &out),
        COSMOS_BAD_ARGUMENT);
    CHECK(out == 99);
    STATUS(cosmos_v1_wire_exact(ctx, NULL, 0, NULL, 0, NULL, COSMOS_MAX_EXACT_WORDS + 1, &out),
        COSMOS_LIMIT);
    CHECK(out == 99);
    contour.closure = COSMOS_CONTOUR_CLOSED;
    STATUS(cosmos_v1_wire_exact(ctx, &line, 1, &contour, 1, words.values, words.count, &out),
        COSMOS_BAD_ARGUMENT);
    CHECK(out == 99);
    contour.closure = COSMOS_CONTOUR_OPEN;
    words.values[1] = 2;
    words.values[2] = 2;
    STATUS(cosmos_v1_wire_exact(ctx, &line, 1, &contour, 1, words.values, words.count, &out),
        COSMOS_GEOMETRY_REJECTED);
    CHECK(out == 99);
    words.values[1] = 0;
    STATUS(cosmos_v1_wire_exact(ctx, &line, 1, &contour, 1, words.values, words.count, &out),
        COSMOS_GEOMETRY_REJECTED);
    CHECK(out == 99);
    line.carrier[1].numerator_words = COSMOS_MAX_RATIONAL_WORDS + 1;
    STATUS(cosmos_v1_wire_exact(ctx, &line, 1, &contour, 1, words.values, words.count, &out),
        COSMOS_LIMIT);
    CHECK(out == 99);

    cosmos_handle empty_wire, empty_region;
    OK(cosmos_v1_wire_exact(ctx, NULL, 0, NULL, 0, NULL, 0, &empty_wire));
    OK(cosmos_v1_region_exact(ctx, NULL, 0, NULL, 0, NULL, 0, &empty_region));
    CHECK(empty_wire != 0 && empty_region != 0);
    cosmos_handle wire = vertical(ctx, ZERO);
    cosmos_handle distance;
    OK(cosmos_v1_distance(ctx, wire, wire, &distance));
    STATUS(cosmos_v1_distance(ctx, empty_wire, distance, &out), COSMOS_BAD_HANDLE);
    CHECK(out == 99);
    OK(cosmos_v1_distance(ctx, empty_region, empty_wire, &out));
    CHECK(out == 0);
    OK(cosmos_v1_release(ctx, wire));
    out = 99;
    STATUS(cosmos_v1_distance(ctx, empty_region, wire, &out), COSMOS_BAD_HANDLE);
    CHECK(out == 99);
    puts("规范分数、幅值容量、字表完整性、轮廓及失败原输出通过");
}

int main(void) {
    cosmos_context *ctx;
    OK(cosmos_v1_open(&ctx));
    fractions_and_lifetime(ctx);
    wide_distance(ctx);
    coordinate_range(ctx);
    analytic_carrier(ctx);
    failures(ctx);
    OK(cosmos_v1_close(ctx));
    return 0;
}
