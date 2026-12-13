#include "round-trace-test.h"
#include <stddef.h>

_Static_assert(sizeof(cosmos_round_span) == 208, "span size");
_Static_assert(offsetof(cosmos_round_span, walk) == 168, "walk offset");
_Static_assert(offsetof(cosmos_round_span, kind) == 200, "kind offset");

static cosmos_handle trace(cosmos_context *ctx, const cosmos_round_support *rows, uint32_t n, cosmos_shape *shape) {
    cosmos_handle value = 0;
    OK(cosmos_v1_trace_round_union(ctx, rows, n, &value));
    CHECK(value);
    OK(cosmos_v1_shape(ctx, value, shape));
    CHECK(shape->kind == COSMOS_KIND_ROUND_TRACE);
    return value;
}

static cosmos_round_span span(cosmos_context *ctx, cosmos_handle h, uint64_t piece, uint64_t index) {
    cosmos_round_span record;
    OK(cosmos_v1_round_trace_span(ctx, h, piece, index, &record));
    CHECK(record.span_count > index && record.source_count && record.reserved == 0);
    return record;
}

static void split(cosmos_context *ctx) {
    cosmos_round_support rows[] = {
        {{0,0}, {10,0}, {0,0}, COSMOS_SEGMENT, 4},
        {{4,0}, {14,0}, {0,0}, COSMOS_SEGMENT, 4}
    };
    cosmos_shape shape;
    const cosmos_handle h = trace(ctx, rows, ARRAY_SIZE(rows), &shape);
    memset(rows, 0, sizeof(rows));
    CHECK(shape.dimension == 2 && shape.walks == 1);
    uint32_t sides = 0;
    cosmos_scalar saved = {0};
    for (uint64_t i = 0; i < shape.edges; ++i) {
        const cosmos_round_span a = span(ctx, h, i, 0);
        CHECK(a.walk == 0 && a.next < shape.edges);
        if (a.kind != COSMOS_SEGMENT) continue;
        CHECK(a.span_count == 3 && a.source_count == 1);
        const cosmos_round_span b = span(ctx, h, i, 1);
        const cosmos_round_span c = span(ctx, h, i, 2);
        CHECK(b.source_count == 2 && c.source_count == 1);
        uint32_t first = 99, last = 99, ids[2] = {99,99};
        OK(cosmos_v1_round_trace_sources(ctx, h, i, 0, 0, 1, &first));
        OK(cosmos_v1_round_trace_sources(ctx, h, i, 2, 0, 1, &last));
        CHECK(first < 2 && last == 1u-first && !(sides & (1u << first)));
        sides |= 1u << first;
        OK(cosmos_v1_round_trace_sources(ctx, h, i, 1, 0, 2, ids));
        CHECK(ids[0] == 0 && ids[1] == 1);
        OK(cosmos_v1_round_trace_sources(ctx, h, i, 1, 2, 0, NULL));
        OK(cosmos_v1_round_trace_sources(ctx, h, i, 1, 1, 1, ids));
        CHECK(ids[0] == 1);
        for (int axis = 0; axis < 2; ++axis) {
            same_knot(ctx, a.coordinates[axis+2], b.coordinates[axis]);
            same_knot(ctx, b.coordinates[axis+2], c.coordinates[axis]);
        }
        saved = b.coordinates[0];
        cosmos_scalar_info info;
        for (int axis = 0; axis < 3; ++axis) {
            OK(cosmos_v1_scalar_info(ctx, b.carrier[axis], &info));
            CHECK(info.form == COSMOS_SCALAR_GENERAL);
        }
        cosmos_scalar fake = saved;
        fake.field = 7;
        STATUS(cosmos_v1_scalar_info(ctx, fake, &info), COSMOS_RANGE);
        fake = saved;
        fake.row = UINT64_MAX;
        STATUS(cosmos_v1_scalar_info(ctx, fake, &info), COSMOS_RANGE);
        ids[0] = 42;
        ids[1] = 43;
        STATUS(cosmos_v1_round_trace_sources(ctx, h, i, 1, 1, 2, ids), COSMOS_RANGE);
        STATUS(cosmos_v1_round_trace_sources(ctx, h, i, 1, UINT64_MAX, 1, ids), COSMOS_RANGE);
        STATUS(cosmos_v1_round_trace_sources(ctx, h, i, 1, 3, 0, NULL), COSMOS_RANGE);
        STATUS(cosmos_v1_round_trace_sources(ctx, h, i, 1, 0, 1, NULL), COSMOS_BAD_ARGUMENT);
        CHECK(ids[0] == 42 && ids[1] == 43);
    }
    CHECK(sides == 3);
    cosmos_round_span out = {0};
    out.kind = 93;
    STATUS(cosmos_v1_round_trace_span(ctx, h, UINT64_C(1)<<32, 0, &out), COSMOS_RANGE);
    STATUS(cosmos_v1_round_trace_span(ctx, h, 0, UINT64_C(1)<<32, &out), COSMOS_RANGE);
    STATUS(cosmos_v1_round_trace_span(ctx, h, shape.edges, 0, &out), COSMOS_RANGE);
    CHECK(out.kind == 93);
    cosmos_cancel *stop;
    OK(cosmos_v1_cancel_open(&stop));
    OK(cosmos_v1_set_cancel(ctx, stop));
    OK(cosmos_v1_cancel_request(stop));
    cosmos_handle area = 77;
    STATUS(cosmos_v1_trace_round_union(ctx, NULL, 0, &area), COSMOS_CANCELLED);
    CHECK(area == 77);
    const cosmos_round_span s = span(ctx, h, 0, 0);
    uint32_t source;
    OK(cosmos_v1_round_trace_sources(ctx, h, 0, 0, 0, 1, &source));
    CHECK(source <= 1);
    OK(cosmos_v1_take_round_region(ctx, h, &area));
    CHECK(area != h && area != 0);
    OK(cosmos_v1_set_cancel(ctx, NULL));
    OK(cosmos_v1_cancel_close(stop));
    cosmos_scalar_info info;
    STATUS(cosmos_v1_scalar_info(ctx, saved, &info), COSMOS_BAD_HANDLE);
    STATUS(cosmos_v1_round_trace_span(ctx, h, 0, 0, &out), COSMOS_BAD_HANDLE);
    STATUS(cosmos_v1_round_trace_span(ctx, area, 0, 0, &out), COSMOS_BAD_HANDLE);
    CHECK(out.kind == 93);
    cosmos_exact_edge e;
    OK(cosmos_v1_exact_edge(ctx, area, 0, &e));
    CHECK(e.walk == s.walk && e.next == s.next && e.kind == s.kind);
    cosmos_shape moved;
    OK(cosmos_v1_shape(ctx, area, &moved));
    CHECK(moved.kind == COSMOS_KIND_ALGEBRAIC_REGION && moved.edges == shape.edges && moved.walks == shape.walks);
    cosmos_location location;
    OK(cosmos_v1_locate(ctx, area, (cosmos_point){7,0}, &location));
    CHECK(location == COSMOS_INTERIOR);
    cosmos_handle sentinel = 94;
    STATUS(cosmos_v1_take_round_region(ctx, h, &sentinel), COSMOS_BAD_HANDLE);
    STATUS(cosmos_v1_take_round_region(ctx, area, &sentinel), COSMOS_BAD_HANDLE);
    CHECK(sentinel == 94);
    OK(cosmos_v1_release(ctx, area));
}

static void duplicates_and_hole(cosmos_context *ctx) {
    const cosmos_round_support input[] = {
        {{0,0}, {10,0}, {0,0}, COSMOS_SEGMENT, 4},
        {{4,0}, {0,0}, {0,0}, COSMOS_ROUND_POINT, 0},
        {{10,0}, {0,0}, {0,0}, COSMOS_SEGMENT, 4},
        {{4,0}, {0,0}, {0,0}, COSMOS_ROUND_POINT, 2},
        {{7,4}, {0,0}, {0,0}, COSMOS_ROUND_POINT, 4},
        {{35,0}, {0,0}, {30,0}, COSMOS_ROUND_CIRCLE, 4}
    };
    cosmos_shape shape;
    const cosmos_handle h = trace(ctx, input, ARRAY_SIZE(input), &shape);
    CHECK(shape.walks == 4);
    int side = 0, tangent = 0, hole = 0, outside = 0;
    for (uint64_t i = 0; i < shape.edges; ++i) {
        uint64_t count = 1;
        for (uint64_t j = 0; j < count; ++j) {
            const cosmos_round_span row = span(ctx, h, i, j);
            count = row.span_count;
            CHECK(row.source_count <= 2);
            uint32_t ids[2];
            OK(cosmos_v1_round_trace_sources(ctx, h, i, j, 0, (uint32_t)row.source_count, ids));
            if (row.source_count == 2) {
                CHECK(ids[0] == 0 && ids[1] == 2);
                if (row.kind == COSMOS_SEGMENT) side = 1;
            } else {
                CHECK(row.kind == COSMOS_ARC_CCW || row.kind == COSMOS_ARC_CW);
                if (ids[0] == 4) tangent = 1;
                else {
                    CHECK(ids[0] == 5);
                    if (row.kind == COSMOS_ARC_CW) hole = 1;
                    else outside = 1;
                }
            }
        }
    }
    CHECK(side && tangent && hole && outside);
    OK(cosmos_v1_release(ctx, h));
}

static void empty_and_full(cosmos_context *ctx) {
    cosmos_shape shape;
    const cosmos_handle h = trace(ctx, NULL, 0, &shape);
    CHECK(shape.dimension == -1 && !shape.edges && !shape.walks);
    cosmos_round_span out = {0};
    STATUS(cosmos_v1_round_trace_span(ctx, h, 0, 0, &out), COSMOS_RANGE);
    cosmos_handle area = 96, last = 0;
    for (uint32_t i = 1; i < COSMOS_MAX_OBJECTS; ++i) {
        OK(cosmos_v1_point(ctx, (cosmos_point){0,0}, &last));
    }
    STATUS(cosmos_v1_take_round_region(ctx, h, &area), COSMOS_LIMIT);
    CHECK(area == 96);
    OK(cosmos_v1_shape(ctx, h, &shape));
    CHECK(shape.kind == COSMOS_KIND_ROUND_TRACE);
    OK(cosmos_v1_release(ctx, last));
    OK(cosmos_v1_take_round_region(ctx, h, &area));
    OK(cosmos_v1_shape(ctx, area, &shape));
    CHECK(shape.kind == COSMOS_KIND_ALGEBRAIC_REGION && shape.dimension == -1);
    OK(cosmos_v1_release(ctx, area));
}

int main(void) {
    cosmos_context *ctx;
    OK(cosmos_v1_open(&ctx));
    split(ctx);
    duplicates_and_hole(ctx);
    empty_and_full(ctx);
    OK(cosmos_v1_close(ctx));
    puts("成品边界切点、来源、生命周期与区域移交通过");
    return 0;
}
