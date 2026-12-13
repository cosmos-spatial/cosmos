#include "query-test.h"
#include <stddef.h>
#include <string.h>

_Static_assert(sizeof(cosmos_round_support) == 32, "support size");
_Static_assert(_Alignof(cosmos_round_support) == 4, "alignment");
_Static_assert(offsetof(cosmos_round_support, start) == 0, "start offset");
_Static_assert(offsetof(cosmos_round_support, end) == 8, "end offset");
_Static_assert(offsetof(cosmos_round_support, center) == 16, "center offset");
_Static_assert(offsetof(cosmos_round_support, kind) == 24, "kind offset");
_Static_assert(offsetof(cosmos_round_support, diameter_nm) == 28, "diameter offset");

static cosmos_handle build(cosmos_context *ctx, const cosmos_round_support *input, uint32_t count) {
    cosmos_handle out = 0;
    OK(cosmos_v1_round_union(ctx, input, count, &out));
    CHECK(out != 0);
    cosmos_shape shape;
    OK(cosmos_v1_shape(ctx, out, &shape));
    CHECK(shape.kind == COSMOS_KIND_ALGEBRAIC_REGION);
    return out;
}

static void locate(cosmos_context *ctx, cosmos_handle h, int x, int y, cosmos_location expected) {
    cosmos_location location = 99;
    OK(cosmos_v1_locate(ctx, h, (cosmos_point){x,y}, &location));
    CHECK(location == expected);
}

static void empty(cosmos_context *ctx, cosmos_handle h) {
    cosmos_shape s;
    OK(cosmos_v1_shape(ctx, h, &s));
    CHECK(s.dimension == COSMOS_DIM_EMPTY && !s.edges && !s.walks);
    OK(cosmos_v1_release(ctx, h));
}

static void reject(cosmos_context *ctx, const cosmos_round_support *input, uint32_t n, cosmos_status status) {
    cosmos_handle out = 12345;
    STATUS(cosmos_v1_round_union(ctx, input, n, &out), status);
    CHECK(out == 12345);
}

static void mixed(cosmos_context *ctx) {
    cosmos_round_support items[] = {
        {{0,0}, {0,0}, {0,0}, COSMOS_ROUND_POINT, 5},
        {{0,0}, {10,0}, {0,0}, COSMOS_SEGMENT, 2},
        {{10,0}, {0,10}, {0,0}, COSMOS_ARC_CCW, 4},
        {{35,0}, {0,0}, {30,0}, COSMOS_ROUND_CIRCLE, 4},
        {{30,0}, {0,0}, {0,0}, COSMOS_ROUND_POINT, 0}
    };
    const cosmos_handle area = build(ctx, items, ARRAY_SIZE(items));
    memset(items, 0, sizeof(items));
    locate(ctx, area, -2, 0, COSMOS_INTERIOR);
    locate(ctx, area, -3, 0, COSMOS_EXTERIOR);
    locate(ctx, area, 4, -1, COSMOS_BOUNDARY);
    locate(ctx, area, 6, 8, COSMOS_INTERIOR);
    locate(ctx, area, -6, -8, COSMOS_EXTERIOR);
    locate(ctx, area, 30, 0, COSMOS_EXTERIOR);
    locate(ctx, area, 33, 0, COSMOS_BOUNDARY);
    locate(ctx, area, 35, 0, COSMOS_INTERIOR);
    locate(ctx, area, 37, 0, COSMOS_BOUNDARY);
    cosmos_shape shape;
    OK(cosmos_v1_shape(ctx, area, &shape));
    CHECK(shape.dimension == COSMOS_DIM_AREA && shape.walks == 3);
    uint64_t segments = 0, arcs = 0;
    for (uint64_t i = 0; i < shape.edges; ++i) {
        cosmos_exact_edge row;
        OK(cosmos_v1_exact_edge(ctx, area, i, &row));
        CHECK(row.next < shape.edges && row.walk < shape.walks);
        if (row.kind == COSMOS_SEGMENT) ++segments;
        else {
            CHECK(row.kind == COSMOS_ARC_CCW || row.kind == COSMOS_ARC_CW);
            ++arcs;
        }
    }
    CHECK(arcs && segments);
    const cosmos_handle mask = rect(ctx, 28, -8, 38, 8);
    cosmos_handle clipped;
    OK(cosmos_v1_intersection(ctx, mask, area, &clipped));
    OK(cosmos_v1_release(ctx, area));
    OK(cosmos_v1_release(ctx, mask));
    locate(ctx, clipped, 35, 0, COSMOS_INTERIOR);
    locate(ctx, clipped, 30, 0, COSMOS_EXTERIOR);
    locate(ctx, clipped, 0, 0, COSMOS_EXTERIOR);
    OK(cosmos_v1_release(ctx, clipped));
}

static void exact(cosmos_context *ctx) {
    const cosmos_round_support dots[] = {
        {{1,-2},{0,0},{0,0},COSMOS_ROUND_POINT,5},
        {{1,-2},{0,0},{0,0},COSMOS_ROUND_POINT,5}
    };
    const cosmos_disk disk = {{1,-2},5};
    const cosmos_handle pad = build(ctx, dots, ARRAY_SIZE(dots));
    cosmos_handle ordinary, delta;
    OK(cosmos_v1_disk_union(ctx, &disk, 1, &ordinary));
    OK(cosmos_v1_xor(ctx, pad, ordinary, &delta));
    OK(cosmos_v1_release(ctx, ordinary));
    OK(cosmos_v1_release(ctx, pad));
    empty(ctx, delta);

    const cosmos_round_support major = {{10,0},{0,10},{0,0},COSMOS_ARC_CW,2};
    const cosmos_handle arc = build(ctx, &major, 1);
    locate(ctx, arc, -6, -8, COSMOS_INTERIOR);
    locate(ctx, arc, 6, 8, COSMOS_EXTERIOR);
    OK(cosmos_v1_release(ctx, arc));
    const cosmos_round_support ring = {{3,4},{0,0},{0,0},COSMOS_ROUND_CIRCLE,10};
    const cosmos_handle filled = build(ctx, &ring, 1);
    locate(ctx, filled, 0, 0, COSMOS_INTERIOR);
    locate(ctx, filled, 10, 0, COSMOS_BOUNDARY);
    OK(cosmos_v1_release(ctx, filled));
}

static void errors(cosmos_context *ctx) {
    cosmos_round_support bad[] = {
        {{1,1},{1,1},{0,0},COSMOS_SEGMENT,0},
        {{1000000001,0},{0,0},{0,0},COSMOS_ROUND_POINT,1}
    };
    reject(ctx, bad, 2, COSMOS_BAD_ARGUMENT);
    const cosmos_round_support reverse[] = {bad[1], bad[0]};
    reject(ctx, reverse, 2, COSMOS_COORDINATE_OUT_OF_RANGE);
    bad[0] = (cosmos_round_support){{3,0},{0,4},{0,0},COSMOS_ARC_CCW,0};
    reject(ctx, bad, 1, COSMOS_BAD_ARGUMENT);
    bad[0] = (cosmos_round_support){{0,0},{0,0},{0,0},COSMOS_ROUND_CIRCLE,1};
    reject(ctx, bad, 1, COSMOS_BAD_ARGUMENT);
    bad[0].kind = UINT32_MAX;
    reject(ctx, bad, 1, COSMOS_BAD_ARGUMENT);
    reject(ctx, NULL, 1, COSMOS_BAD_ARGUMENT);
    STATUS(cosmos_v1_round_union(ctx, NULL, 0, NULL), COSMOS_BAD_ARGUMENT);
    empty(ctx, build(ctx, NULL, 0));
    const cosmos_round_support zero = {{0,0},{1,1},{0,0},COSMOS_SEGMENT,0};
    empty(ctx, build(ctx, &zero, 1));
    cosmos_cancel *stop;
    OK(cosmos_v1_cancel_open(&stop));
    OK(cosmos_v1_set_cancel(ctx, stop));
    const cosmos_round_support dot = {{0,0},{0,0},{0,0},COSMOS_ROUND_POINT,6};
    const cosmos_handle h = build(ctx, &dot, 1);
    OK(cosmos_v1_cancel_request(stop));
    reject(ctx, &dot, 1, COSMOS_CANCELLED);
    reject(ctx, bad, 2, COSMOS_CANCELLED);
    reject(ctx, NULL, 0, COSMOS_CANCELLED);
    OK(cosmos_v1_set_cancel(ctx, NULL));
    OK(cosmos_v1_cancel_close(stop));
    locate(ctx, h, 3, 0, COSMOS_BOUNDARY);
    OK(cosmos_v1_release(ctx, h));
}

int main(void) {
    cosmos_context *ctx;
    OK(cosmos_v1_open(&ctx));
    mixed(ctx);
    exact(ctx);
    errors(ctx);
    OK(cosmos_v1_close(ctx));
    puts("异宽材料、半纳米、圆弧方向、整圆孔与后续布尔通过");
    return 0;
}
