#include "query-test.h"
#include <stddef.h>

_Static_assert(sizeof(cosmos_region_step) == 16, "region step size");
_Static_assert(offsetof(cosmos_region_step, operation) == 8, "operation offset");
_Static_assert(offsetof(cosmos_region_step, reserved) == 12, "reserved offset");

static cosmos_handle run(cosmos_context *ctx, cosmos_handle seed, const cosmos_region_step *steps, uint32_t n) {
    cosmos_handle h;
    cosmos_shape s;
    OK(cosmos_v1_mixed_region_chain(ctx, seed, steps, n, &h));
    OK(cosmos_v1_shape(ctx, h, &s));
    CHECK(h && h != seed && s.kind == COSMOS_KIND_ALGEBRAIC_REGION);
    return h;
}

static void locate(cosmos_context *ctx, cosmos_handle h, int x, int y, cosmos_location want) {
    cosmos_location value;
    OK(cosmos_v1_locate(ctx, h, (cosmos_point){x,y}, &value));
    CHECK(value == want);
}

static void same(cosmos_context *ctx, cosmos_handle a, cosmos_handle b) {
    cosmos_handle delta;
    cosmos_shape s;
    OK(cosmos_v1_xor(ctx, a, b, &delta));
    OK(cosmos_v1_shape(ctx, delta, &s));
    CHECK(s.dimension == COSMOS_DIM_EMPTY);
    OK(cosmos_v1_release(ctx, delta));
}

static void ordered(cosmos_context *ctx) {
    const cosmos_handle board = rect(ctx, 0, 0, 40, 20);
    const cosmos_handle patch = rect(ctx, 18, 8, 22, 12);
    const cosmos_round_support slot = {{20,-5},{20,25},{0,0},COSMOS_SEGMENT,9};
    cosmos_handle cut, tmp, staged, empty, old = 87;
    OK(cosmos_v1_round_union(ctx, &slot, 1, &cut));
    OK(cosmos_v1_round_union(ctx, NULL, 0, &empty));
    const cosmos_region_step subtract = {cut, COSMOS_DIFFERENCE, 0};
    const cosmos_region_step plate = {patch, COSMOS_UNION, 0};
    const cosmos_region_step forward[] = {subtract, plate};
    const cosmos_region_step reverse[] = {plate, subtract};
    const cosmos_handle a = run(ctx, board, forward, ARRAY_SIZE(forward));
    const cosmos_handle b = run(ctx, board, reverse, ARRAY_SIZE(reverse));
    OK(cosmos_v1_difference(ctx, board, cut, &tmp));
    OK(cosmos_v1_union(ctx, tmp, patch, &staged));
    same(ctx, a, staged);
    same(ctx, b, tmp);
    OK(cosmos_v1_release(ctx, tmp));
    OK(cosmos_v1_release(ctx, staged));
    STATUS(cosmos_v1_region_chain(ctx, board, forward, ARRAY_SIZE(forward), &old), COSMOS_BAD_HANDLE);
    STATUS(cosmos_v1_region_chain(ctx, cut, NULL, 0, &old), COSMOS_BAD_HANDLE);
    CHECK(old == 87);
    OK(cosmos_v1_region_chain(ctx, board, &plate, 1, &old));
    cosmos_shape s;
    OK(cosmos_v1_shape(ctx, old, &s));
    CHECK(s.kind == COSMOS_KIND_REGION);
    OK(cosmos_v1_release(ctx, old));

    const cosmos_region_step repeated[] = {
        {board, COSMOS_INTERSECTION, 0}, {cut, COSMOS_XOR, 0}, {cut, COSMOS_XOR, 0}
    };
    const cosmos_handle crop = run(ctx, cut, repeated, ARRAY_SIZE(repeated));
    OK(cosmos_v1_intersection(ctx, cut, board, &staged));
    same(ctx, crop, staged);
    OK(cosmos_v1_release(ctx, staged));
    const cosmos_region_step clear[] = {{empty, COSMOS_INTERSECTION, 0}, plate};
    const cosmos_handle island = run(ctx, cut, clear, ARRAY_SIZE(clear));
    same(ctx, island, patch);
    const cosmos_handle seed_copy = run(ctx, cut, NULL, 0);
    const cosmos_handle board_copy = run(ctx, board, NULL, 0);
    same(ctx, seed_copy, cut);
    same(ctx, board_copy, board);
    OK(cosmos_v1_release(ctx, board));
    OK(cosmos_v1_release(ctx, patch));
    OK(cosmos_v1_release(ctx, cut));
    OK(cosmos_v1_release(ctx, empty));
    locate(ctx, a, 20, 10, COSMOS_INTERIOR);
    locate(ctx, b, 20, 10, COSMOS_EXTERIOR);
    locate(ctx, a, 15, 5, COSMOS_INTERIOR);
    locate(ctx, a, 16, 5, COSMOS_EXTERIOR);
    locate(ctx, crop, 20, 22, COSMOS_EXTERIOR);
    locate(ctx, seed_copy, 20, 22, COSMOS_INTERIOR);
    locate(ctx, board_copy, 20, 20, COSMOS_BOUNDARY);
    locate(ctx, island, 20, 10, COSMOS_INTERIOR);
    const cosmos_handle results[] = {a, b, crop, seed_copy, board_copy, island};
    for (uint32_t i = 0; i < ARRAY_SIZE(results); ++i) OK(cosmos_v1_release(ctx, results[i]));
}

static void failures_and_full(cosmos_context *ctx) {
    cosmos_context *other;
    OK(cosmos_v1_open(&other));
    const cosmos_handle foreign = rect(other, 0, 0, 20, 20);
    const cosmos_handle board = rect(ctx, 0, 0, 40, 20);
    const cosmos_handle stale = rect(ctx, 1, 1, 4, 4);
    OK(cosmos_v1_release(ctx, stale));
    cosmos_handle out = 83, point, last = 0;
    OK(cosmos_v1_point(ctx, (cosmos_point){0,0}, &point));
    const cosmos_handle bad[] = {foreign, stale, point};
    for (uint32_t i = 0; i < ARRAY_SIZE(bad); ++i) {
        const cosmos_region_step items[] = {{board, COSMOS_UNION, 0}, {bad[i], COSMOS_DIFFERENCE, 0}};
        STATUS(cosmos_v1_mixed_region_chain(ctx, board, items, ARRAY_SIZE(items), &out), COSMOS_BAD_HANDLE);
        STATUS(cosmos_v1_mixed_region_chain(ctx, bad[i], NULL, 0, &out), COSMOS_BAD_HANDLE);
        CHECK(out == 83);
    }
    OK(cosmos_v1_close(other));
    const cosmos_region_step wrong = {point, 4, 0}, reserved = {board, COSMOS_UNION, 1};
    STATUS(cosmos_v1_mixed_region_chain(ctx, board, &wrong, 1, &out), COSMOS_BAD_ARGUMENT);
    STATUS(cosmos_v1_mixed_region_chain(ctx, board, &reserved, 1, &out), COSMOS_BAD_ARGUMENT);
    CHECK(out == 83);
    cosmos_cancel *stop;
    OK(cosmos_v1_cancel_open(&stop));
    OK(cosmos_v1_set_cancel(ctx, stop));
    OK(cosmos_v1_cancel_request(stop));
    STATUS(cosmos_v1_mixed_region_chain(ctx, board, &reserved, 1, &out), COSMOS_CANCELLED);
    CHECK(out == 83);
    OK(cosmos_v1_set_cancel(ctx, NULL));
    OK(cosmos_v1_cancel_close(stop));
    for (uint32_t i = 2; i < COSMOS_MAX_OBJECTS; ++i)
        OK(cosmos_v1_point(ctx, (cosmos_point){0,0}, &last));
    const cosmos_region_step remove = {board, COSMOS_DIFFERENCE, 0};
    STATUS(cosmos_v1_mixed_region_chain(ctx, board, &remove, 1, &out), COSMOS_LIMIT);
    CHECK(out == 83);
    locate(ctx, board, 20, 10, COSMOS_INTERIOR);
    OK(cosmos_v1_release(ctx, last));
    const cosmos_handle empty = run(ctx, board, &remove, 1);
    locate(ctx, empty, 20, 10, COSMOS_EXTERIOR);
    OK(cosmos_v1_release(ctx, empty));
}

int main(void) {
    cosmos_context *ctx;
    OK(cosmos_v1_open(&ctx));
    ordered(ctx);
    failures_and_full(ctx);
    OK(cosmos_v1_close(ctx));
    puts("有序混合布尔链的加工顺序、精确槽宽、重复、空集、释放和失败原子性通过");
    return 0;
}
