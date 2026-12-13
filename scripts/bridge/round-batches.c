#include "query-test.h"

typedef cosmos_round_support row;

static cosmos_shape shape(cosmos_context *ctx, cosmos_handle h, uint32_t kind, int dim) {
    cosmos_shape s;
    OK(cosmos_v1_shape(ctx, h, &s));
    CHECK(s.kind == kind && s.dimension == dim);
    return s;
}

static void where(cosmos_context *ctx, cosmos_handle area, int x, int inside) {
    cosmos_location value;
    OK(cosmos_v1_locate(ctx, area, (cosmos_point){x,0}, &value));
    CHECK(value == (inside ? COSMOS_INTERIOR : COSMOS_EXTERIOR));
}

/* 两批共用中间两行，原始存储只有四行。中间的重复焊盘在各批都只覆盖一次。 */
static void same_storage(cosmos_context *ctx) {
    const row pads[] = {
        {{-15,0},{0,0},{0,0},COSMOS_ROUND_POINT,3},
        {{0,0},{0,0},{0,0},COSMOS_ROUND_POINT,6},
        {{0,0},{0,0},{0,0},COSMOS_ROUND_POINT,6},
        {{15,0},{0,0},{0,0},COSMOS_ROUND_POINT,5}
    };
    const int keep[][3] = {{1,1,1}, {0,1,0}, {1,0,0}, {1,0,1}};
    cosmos_handle a, b, result, staged, delta;
    OK(cosmos_v1_round_union(ctx, pads, 3, &a));
    OK(cosmos_v1_round_union(ctx, pads + 1, 3, &b));
    for (uint32_t op = 0; op < 4; ++op) {
        OK(cosmos_v1_round_boolean(ctx, op, pads, 3, pads + 1, 3, &result));
        shape(ctx, result, COSMOS_KIND_ALGEBRAIC_REGION, 2);
        for (int j = 0; j != 3; ++j) where(ctx, result, 15 * (j - 1), keep[op][j]);
        switch (op) {
            case COSMOS_UNION: OK(cosmos_v1_union(ctx, a, b, &staged)); break;
            case COSMOS_INTERSECTION: OK(cosmos_v1_intersection(ctx, a, b, &staged)); break;
            case COSMOS_DIFFERENCE: OK(cosmos_v1_difference(ctx, a, b, &staged)); break;
            default: OK(cosmos_v1_xor(ctx, a, b, &staged)); break;
        }
        OK(cosmos_v1_xor(ctx, result, staged, &delta));
        shape(ctx, delta, COSMOS_KIND_ALGEBRAIC_REGION, -1);
        OK(cosmos_v1_release(ctx, delta));
        OK(cosmos_v1_release(ctx, staged));
        OK(cosmos_v1_release(ctx, result));
    }
    OK(cosmos_v1_release(ctx, a));
    OK(cosmos_v1_release(ctx, b));
    OK(cosmos_v1_round_boolean(ctx, COSMOS_DIFFERENCE, pads + 1, 3, pads, 3, &result));
    where(ctx, result, 15, 1);
    where(ctx, result, -15, 0);
    OK(cosmos_v1_release(ctx, result));
    OK(cosmos_v1_round_boolean(ctx, COSMOS_XOR, pads, 4, pads, 4, &result));
    shape(ctx, result, COSMOS_KIND_ALGEBRAIC_REGION, -1);
    OK(cosmos_v1_release(ctx, result));
}

static void half(cosmos_context *ctx, cosmos_handle part, int x, int y) {
    cosmos_handle p, d;
    int32_t order = 0;
    OK(cosmos_v1_point(ctx, (cosmos_point){x,y}, &p));
    const cosmos_operand a = {part,0,0,COSMOS_OPERAND_SET,0};
    const cosmos_operand b = {p,0,0,COSMOS_OPERAND_OBJECT,0};
    OK(cosmos_v1_distance_between(ctx, a, b, &d));
    OK(cosmos_v1_compare_distance(ctx, d, 0, &order));
    CHECK(order > 0);
    OK(cosmos_v1_compare_distance(ctx, d, 1, &order));
    CHECK(order < 0);
    OK(cosmos_v1_release(ctx, d));
    OK(cosmos_v1_release(ctx, p));
}

static void contacts(cosmos_context *ctx) {
    const row a[] = {
        {{0,0},{10,0},{0,0},COSMOS_SEGMENT,3},
        {{20,0},{0,0},{0,0},COSMOS_ROUND_POINT,3},
        {{35,0},{0,0},{0,0},COSMOS_ROUND_POINT,8}
    };
    const row b[] = {
        {{0,4},{10,4},{0,0},COSMOS_SEGMENT,5},
        {{23,0},{0,0},{0,0},COSMOS_ROUND_POINT,3},
        {{34,0},{0,0},{0,0},COSMOS_ROUND_POINT,4}
    };
    cosmos_handle report, parts[3], area;
    OK(cosmos_v1_round_intersection_all(ctx, a, 3, b, 3, &report));
    shape(ctx, report, COSMOS_KIND_ALGEBRAIC_INTERSECTION, 2);
    half(ctx, report, 21, 0);
    OK(cosmos_v1_take_parts(ctx, report, parts));
    where(ctx, parts[0], 34, 1);
    CHECK(shape(ctx, parts[1], COSMOS_KIND_EROSION_CURVES, 1).edges == 1);
    CHECK(shape(ctx, parts[2], COSMOS_KIND_EROSION_POINTS, 0).points == 1);
    /* 共边 y=1.5，外切孤点 x=21.5，向任一整纳米格点吸附都会失去严格界。 */
    half(ctx, parts[1], 5, 1);
    half(ctx, parts[2], 21, 0);
    for (int i = 0; i < 3; ++i) OK(cosmos_v1_release(ctx, parts[i]));
    OK(cosmos_v1_round_boolean(ctx, COSMOS_INTERSECTION, a, 2, b, 2, &area));
    shape(ctx, area, COSMOS_KIND_ALGEBRAIC_REGION, -1);
    OK(cosmos_v1_release(ctx, area));
    const row core = {{0,0},{0,0},{0,0},COSMOS_ROUND_POINT,6};
    const row ring = {{5,0},{0,0},{0,0},COSMOS_ROUND_CIRCLE,4};
    const row arc = {{-5,0},{5,0},{0,0},COSMOS_ARC_CW,4};
    OK(cosmos_v1_round_intersection_all(ctx, &core, 1, &arc, 1, &report));
    shape(ctx, report, COSMOS_KIND_ALGEBRAIC_INTERSECTION, 1);
    OK(cosmos_v1_release(ctx, report));
    OK(cosmos_v1_round_boolean(ctx, COSMOS_UNION, &ring, 1, &core, 1, &area));
    CHECK(shape(ctx, area, COSMOS_KIND_ALGEBRAIC_REGION, 2).walks == 1);
    where(ctx, area, 0, 1);
    OK(cosmos_v1_release(ctx, area));
}

static void empty_and_failure(cosmos_context *ctx) {
    const row pad = {{0,0},{0,0},{0,0},COSMOS_ROUND_POINT,5};
    const row invalid = {{0,0},{0,0},{0,0},COSMOS_SEGMENT,0};
    const row beyond = {{1000000001,0},{0,0},{0,0},COSMOS_ROUND_POINT,0};
    cosmos_handle h = 81;
    STATUS(cosmos_v1_round_boolean(ctx, 4, &pad, 1, NULL, 0, &h), COSMOS_BAD_ARGUMENT);
    STATUS(cosmos_v1_round_boolean(ctx, COSMOS_DIFFERENCE, NULL, 0, &beyond, 1, &h), COSMOS_COORDINATE_OUT_OF_RANGE);
    STATUS(cosmos_v1_round_intersection_all(ctx, NULL, 0, &invalid, 1, &h), COSMOS_BAD_ARGUMENT);
    STATUS(cosmos_v1_round_intersection_all(ctx, &beyond, 1, &invalid, 1, &h), COSMOS_COORDINATE_OUT_OF_RANGE);
    STATUS(cosmos_v1_round_boolean(ctx, COSMOS_UNION, &invalid, 1, &beyond, 1, &h), COSMOS_BAD_ARGUMENT);
    CHECK(h == 81);
    cosmos_cancel *stop;
    OK(cosmos_v1_cancel_open(&stop));
    OK(cosmos_v1_set_cancel(ctx, stop));
    OK(cosmos_v1_cancel_request(stop));
    STATUS(cosmos_v1_round_boolean(ctx, 4, &pad, 1, &pad, 1, &h), COSMOS_CANCELLED);
    STATUS(cosmos_v1_round_intersection_all(ctx, &pad, 1, &invalid, 1, &h), COSMOS_CANCELLED);
    CHECK(h == 81);
    OK(cosmos_v1_set_cancel(ctx, NULL));
    OK(cosmos_v1_cancel_close(stop));
    OK(cosmos_v1_round_intersection_all(ctx, NULL, 0, &pad, 1, &h));
    shape(ctx, h, COSMOS_KIND_ALGEBRAIC_INTERSECTION, -1);
    OK(cosmos_v1_release(ctx, h));
    OK(cosmos_v1_round_boolean(ctx, COSMOS_DIFFERENCE, &pad, 1, NULL, 0, &h));
    where(ctx, h, 0, 1);
    OK(cosmos_v1_release(ctx, h));

    for (uint32_t i = 1; i < COSMOS_MAX_OBJECTS; ++i)
        OK(cosmos_v1_point(ctx, (cosmos_point){0,0}, &h));
    OK(cosmos_v1_round_intersection_all(ctx, &pad, 1, &pad, 1, &h));
    cosmos_handle out = 36;
    STATUS(cosmos_v1_round_boolean(ctx, COSMOS_UNION, &pad, 1, NULL, 0, &out), COSMOS_LIMIT);
    CHECK(out == 36);
    shape(ctx, h, COSMOS_KIND_ALGEBRAIC_INTERSECTION, 2);
    OK(cosmos_v1_release(ctx, h));
    OK(cosmos_v1_round_boolean(ctx, COSMOS_UNION, &pad, 1, NULL, 0, &out));
    shape(ctx, out, COSMOS_KIND_ALGEBRAIC_REGION, 2);
    OK(cosmos_v1_release(ctx, out));
}

int main(void) {
    cosmos_context *ctx;
    OK(cosmos_v1_open(&ctx));
    same_storage(ctx);
    contacts(ctx);
    empty_and_failure(ctx);
    OK(cosmos_v1_close(ctx));
    puts("双批四种布尔、面线点交集、半纳米接触及末槽交付通过");
    return 0;
}
