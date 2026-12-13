#include "round-trace-test.h"
#include <stddef.h>

_Static_assert(sizeof(cosmos_round_boolean_span) == 216, "boolean span size");
_Static_assert(offsetof(cosmos_round_boolean_span, walk) == 168, "walk offset");
_Static_assert(offsetof(cosmos_round_boolean_span, left_count) == 192, "left count offset");
_Static_assert(offsetof(cosmos_round_boolean_span, kind) == 208, "kind offset");

typedef cosmos_round_support row;
typedef cosmos_round_boolean_span piece_span;

static cosmos_handle build(cosmos_context *ctx, cosmos_boolean_op op, const row *a, uint32_t n,
                           const row *b, uint32_t m, cosmos_shape *s) {
    cosmos_handle h = 0;
    OK(cosmos_v1_trace_round_boolean(ctx, op, a, n, b, m, &h));
    OK(cosmos_v1_shape(ctx, h, s));
    CHECK(s->kind == COSMOS_KIND_ROUND_BOOLEAN_TRACE);
    CHECK(s->dimension == (s->edges ? 2 : -1));
    return h;
}

static piece_span read_span(cosmos_context *ctx, cosmos_handle h, uint64_t i, uint64_t j) {
    piece_span v;
    OK(cosmos_v1_round_boolean_span(ctx, h, i, j, &v));
    CHECK(v.span_count > j && (v.left_count || v.right_count));
    CHECK(v.reverse_mask <= 3);
    CHECK(v.left_count || !(v.reverse_mask & COSMOS_ROUND_LEFT_REVERSED));
    CHECK(v.right_count || !(v.reverse_mask & COSMOS_ROUND_RIGHT_REVERSED));
    return v;
}

static void shared(cosmos_context *ctx) {
    /* 同一数组，第二批从中间开始。中间开段取两列，并保留第一批内的两个原号。 */
    row wires[] = {
        {{0,0},{10,0},{0,0},COSMOS_SEGMENT,4},
        {{14,0},{4,0},{0,0},COSMOS_SEGMENT,4}
    };
    cosmos_shape shape;
    cosmos_handle single;
    OK(cosmos_v1_trace_round_union(ctx, wires, 2, &single));
    const cosmos_handle h = build(ctx, COSMOS_UNION, wires, 2, wires+1, 1, &shape);
    memset(wires, 0, sizeof(wires));
    CHECK(shape.walks == 1);
    uint32_t sides = 0;
    cosmos_scalar saved = {0};
    for (uint64_t i = 0; i < shape.edges; ++i) {
        const piece_span a = read_span(ctx, h, i, 0);
        CHECK(a.walk == 0 && a.next < shape.edges && !a.reverse_mask);
        if (a.kind != COSMOS_SEGMENT) continue;
        const piece_span b = read_span(ctx, h, i, 1);
        const piece_span c = read_span(ctx, h, i, 2);
        CHECK(a.span_count == 3 && a.left_count == 1 && c.left_count == 1);
        CHECK(a.right_count + c.right_count == 1);
        CHECK(b.left_count == 2 && b.right_count == 1 && !b.reverse_mask && !c.reverse_mask);
        for (int axis = 0; axis < 2; ++axis) {
            same_knot(ctx, a.coordinates[axis+2], b.coordinates[axis]);
            same_knot(ctx, b.coordinates[axis+2], c.coordinates[axis]);
        }
        uint32_t left[2], id = 70;
        OK(cosmos_v1_round_boolean_sources(ctx, h, i, 1, COSMOS_ROUND_LEFT, 0, 2, left));
        CHECK(left[0] == 0 && left[1] == 1);
        OK(cosmos_v1_round_boolean_sources(ctx, h, i, 1, COSMOS_ROUND_RIGHT, 0, 1, &id));
        CHECK(id == 0);
        OK(cosmos_v1_round_boolean_sources(ctx, h, i, 1, COSMOS_ROUND_LEFT, 1, 1, &id));
        CHECK(id == 1);
        const uint64_t missing = a.right_count ? 2 : 0;
        sides |= 1u << (unsigned)missing;
        OK(cosmos_v1_round_boolean_sources(ctx, h, i, missing, COSMOS_ROUND_RIGHT, 0, 0, NULL));
        OK(cosmos_v1_round_boolean_sources(ctx, h, i, 1, COSMOS_ROUND_LEFT, 2, 0, NULL));
        STATUS(cosmos_v1_round_boolean_sources(ctx, h, i, missing, 1, 0, 1, &id), COSMOS_RANGE);
        STATUS(cosmos_v1_round_boolean_sources(ctx, h, i, 1, 0, UINT64_MAX, 1, &id), COSMOS_RANGE);
        STATUS(cosmos_v1_round_boolean_sources(ctx, h, i, 1, 2, 0, 1, &id), COSMOS_BAD_ARGUMENT);
        STATUS(cosmos_v1_round_boolean_sources(ctx, h, i, 1, 0, 1, 2, left), COSMOS_RANGE);
        CHECK(id == 1 && left[0] == 0 && left[1] == 1);
        saved = b.coordinates[0];
    }
    CHECK(sides == 5);
    cosmos_scalar_info info;
    cosmos_scalar fake = saved;
    fake.field = 7;
    STATUS(cosmos_v1_scalar_info(ctx, fake, &info), COSMOS_RANGE);
    fake = saved;
    fake.row = UINT64_MAX;
    STATUS(cosmos_v1_scalar_info(ctx, fake, &info), COSMOS_RANGE);
    fake = saved;
    fake.owner = single;
    STATUS(cosmos_v1_scalar_info(ctx, fake, &info), COSMOS_BAD_HANDLE);
    cosmos_round_span old;
    OK(cosmos_v1_round_trace_span(ctx, single, 0, 0, &old));
    fake = old.coordinates[0];
    fake.owner = h;
    STATUS(cosmos_v1_scalar_info(ctx, fake, &info), COSMOS_BAD_HANDLE);
    STATUS(cosmos_v1_round_trace_span(ctx, h, 0, 0, &old), COSMOS_BAD_HANDLE);
    piece_span bad = {0};
    bad.kind = 87;
    STATUS(cosmos_v1_round_boolean_span(ctx, single, 0, 0, &bad), COSMOS_BAD_HANDLE);
    STATUS(cosmos_v1_round_boolean_span(ctx, h, UINT64_C(1)<<32, 0, &bad), COSMOS_RANGE);
    STATUS(cosmos_v1_round_boolean_span(ctx, h, 0, UINT64_C(1)<<32, &bad), COSMOS_RANGE);
    CHECK(bad.kind == 87);
    OK(cosmos_v1_release(ctx, single));
    cosmos_handle out = 74;
    cosmos_cancel *stop;
    OK(cosmos_v1_cancel_open(&stop));
    OK(cosmos_v1_set_cancel(ctx, stop));
    OK(cosmos_v1_cancel_request(stop));
    STATUS(cosmos_v1_trace_round_boolean(ctx, 4, NULL, 0, NULL, 0, &out), COSMOS_CANCELLED);
    CHECK(out == 74);
    const piece_span v = read_span(ctx, h, 0, 0);
    OK(cosmos_v1_scalar_info(ctx, saved, &info));
    OK(cosmos_v1_scalar_info(ctx, v.carrier[2], &info));
    OK(cosmos_v1_take_round_region(ctx, h, &out));
    STATUS(cosmos_v1_scalar_info(ctx, saved, &info), COSMOS_BAD_HANDLE);
    STATUS(cosmos_v1_round_boolean_span(ctx, h, 0, 0, &bad), COSMOS_BAD_HANDLE);
    OK(cosmos_v1_set_cancel(ctx, NULL));
    OK(cosmos_v1_cancel_close(stop));
    const cosmos_shape before = shape;
    OK(cosmos_v1_shape(ctx, out, &shape));
    CHECK(shape.kind == COSMOS_KIND_ALGEBRAIC_REGION && shape.edges == before.edges && shape.walks == 1);
    OK(cosmos_v1_release(ctx, out));
}

static void directions(cosmos_context *ctx) {
    const row a = {{0,0},{10,0},{0,0},COSMOS_SEGMENT,4};
    const row b = {{10,4},{0,4},{0,0},COSMOS_SEGMENT,4};
    cosmos_shape shape;
    cosmos_handle h = build(ctx, COSMOS_DIFFERENCE, &a, 1, &b, 1, &shape);
    uint32_t both = 0;
    for (uint64_t i = 0; i < shape.edges; ++i) {
        const uint64_t count = read_span(ctx, h, i, 0).span_count;
        for (uint64_t j = 0; j < count; ++j) {
            const piece_span v = read_span(ctx, h, i, j);
            if (v.span_count > 1 && !j) printf("共边差集规范片 %llu 有 %llu 个子片\n",
                (unsigned long long)i, (unsigned long long)count);
            CHECK(v.left_count == 1 && v.span_count == count);
            uint32_t source;
            OK(cosmos_v1_round_boolean_sources(ctx, h, i, j, COSMOS_ROUND_LEFT, 0, 1, &source));
            CHECK(source == 0);
            if (v.right_count) {
                CHECK(v.right_count == 1);
                OK(cosmos_v1_round_boolean_sources(ctx, h, i, j, COSMOS_ROUND_RIGHT, 0, 1, &source));
                CHECK(source == 0);
                CHECK(v.kind == COSMOS_SEGMENT && v.reverse_mask == COSMOS_ROUND_RIGHT_REVERSED);
                ++both;
            } else CHECK(!v.reverse_mask);
        }
    }
    CHECK(both == 1);
    OK(cosmos_v1_release(ctx, h));
    h = build(ctx, COSMOS_INTERSECTION, &a, 1, &b, 1, &shape);
    CHECK(!shape.edges);
    piece_span empty;
    STATUS(cosmos_v1_round_boolean_span(ctx, h, 0, 0, &empty), COSMOS_RANGE);
    OK(cosmos_v1_release(ctx, h));

    const row disk = {{0,0},{0,0},{0,0},COSMOS_ROUND_POINT,18};
    const row core[] = {
        {{1,0},{0,0},{0,0},COSMOS_ROUND_POINT,0},
        {{1,0},{0,0},{0,0},COSMOS_ROUND_POINT,3}
    };
    /* 大盘在右，异或后的内孔来自左批的第 1 号，反向位只能是左。 */
    h = build(ctx, COSMOS_XOR, core, 2, &disk, 1, &shape);
    CHECK(shape.walks == 2);
    uint32_t hole = 0, outer = 0;
    for (uint64_t i = 0; i < shape.edges; ++i) {
        const uint64_t count = read_span(ctx, h, i, 0).span_count;
        for (uint64_t j = 0; j < count; ++j) {
            const piece_span v = read_span(ctx, h, i, j);
            uint32_t id;
            CHECK(v.span_count == count);
            if (v.kind == COSMOS_ARC_CW) {
                CHECK(v.reverse_mask == COSMOS_ROUND_LEFT_REVERSED && v.left_count == 1 && !v.right_count);
                OK(cosmos_v1_round_boolean_sources(ctx, h, i, j, COSMOS_ROUND_LEFT, 0, 1, &id));
                CHECK(id == 1);
                ++hole;
            } else {
                CHECK(v.kind == COSMOS_ARC_CCW && !v.reverse_mask && !v.left_count && v.right_count == 1);
                OK(cosmos_v1_round_boolean_sources(ctx, h, i, j, COSMOS_ROUND_RIGHT, 0, 1, &id));
                CHECK(id == 0);
                ++outer;
            }
        }
    }
    CHECK(hole && outer);
    OK(cosmos_v1_release(ctx, h));
    h = build(ctx, COSMOS_INTERSECTION, &disk, 1, &disk, 1, &shape);
    CHECK(shape.edges);
    for (uint64_t i = 0; i < shape.edges; ++i) {
        const uint64_t count = read_span(ctx, h, i, 0).span_count;
        for (uint64_t j = 0; j < count; ++j) {
            const piece_span v = read_span(ctx, h, i, j);
            CHECK(v.left_count == 1 && v.right_count == 1 && !v.reverse_mask);
        }
    }
    OK(cosmos_v1_release(ctx, h));
    cosmos_handle sentinel = 63;
    STATUS(cosmos_v1_trace_round_boolean(ctx, 4, &a, 1, &b, 1, &sentinel), COSMOS_BAD_ARGUMENT);
    CHECK(sentinel == 63);
}

int main(void) {
    cosmos_context *ctx;
    OK(cosmos_v1_open(&ctx));
    shared(ctx);
    directions(ctx);
    OK(cosmos_v1_close(ctx));
    puts("双批布尔的双侧来源、反向位、内部切点与区域移交通过");
    return 0;
}
