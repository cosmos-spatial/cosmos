#include "query-test.h"

static const cosmos_rational horizontal[] = {{0,0,1},{0,0,1},{1,1,1},{0,0,1}};
static const uint32_t unit[] = {1,1,1,1,1};
static const cosmos_rational reversed[] = {{1,1,1},{0,0,1},{-1,1,1},{0,0,1}};
static const uint32_t flipped[] = {12,1,1,2,1,1};

static cosmos_handle project(cosmos_context *ctx, cosmos_handle input) {
    cosmos_handle result;
    OK(cosmos_v1_project(ctx, input, horizontal, unit, ARRAY_SIZE(unit), &result));
    OK(cosmos_v1_release(ctx, input));
    return result;
}

static cosmos_handle change(cosmos_context *ctx, cosmos_handle input,
                            const cosmos_rational *values, const uint32_t *words, uint32_t count) {
    cosmos_handle result = 0;
    OK(cosmos_v1_projection_reframe(ctx, input, values, words, count, &result));
    CHECK(result && result != input);
    return result;
}

static void count_rows(cosmos_context *ctx, cosmos_handle owner, uint64_t count) {
    cosmos_projection_info info;
    OK(cosmos_v1_projection_info(ctx, owner, &info));
    CHECK(info.count == count);
}

static void endpoints(cosmos_context *ctx, cosmos_handle owner, uint64_t index, int a, int b) {
    cosmos_projection_interval row;
    OK(cosmos_v1_projection_interval(ctx, owner, index, &row));
    CHECK(row.is_point == (uint32_t)(a == b));
    CHECK(rational_integer(ctx, row.endpoints[0]) == a);
    CHECK(rational_integer(ctx, row.endpoints[1]) == b);
}

static void reject_change(cosmos_context *ctx, cosmos_handle input, const cosmos_rational *values,
                         const uint32_t *words, uint32_t count, cosmos_status error) {
    cosmos_handle h = 91;
    STATUS(cosmos_v1_projection_reframe(ctx, input, values, words, count, &h), error);
    CHECK(h == 91);
}

static void reject_sets(cosmos_context *ctx, cosmos_handle a, cosmos_handle b, cosmos_status error) {
    cosmos_handle h = 92;
    STATUS(cosmos_v1_union(ctx, a, b, &h), error);
    CHECK(h == 92);
    STATUS(cosmos_v1_intersection(ctx, b, a, &h), error);
    CHECK(h == 92);
}

/* 投影 [0,4] 与 {10}。换到 x = 12 - 2t，参数序成为 {1}、[4,6]。 */
static void assemble(cosmos_context *ctx) {
    cosmos_handle dot, joined, combined, common, self;
    const cosmos_handle strip = project(ctx, rect(ctx, 0, 0, 4, 3));
    OK(cosmos_v1_point(ctx, (cosmos_point){10, -5}, &dot));
    const cosmos_handle point = project(ctx, dot);
    OK(cosmos_v1_union(ctx, strip, point, &joined));
    OK(cosmos_v1_release(ctx, strip));
    OK(cosmos_v1_release(ctx, point));

    const cosmos_handle back = change(ctx, joined, reversed, flipped, ARRAY_SIZE(flipped));
    reject_sets(ctx, back, joined, COSMOS_BAD_ARGUMENT);
    OK(cosmos_v1_release(ctx, joined));
    count_rows(ctx, back, 2);
    endpoints(ctx, back, 0, 1, 1);
    endpoints(ctx, back, 1, 4, 6);
    const uint32_t half[] = {1,1,1,2,1};
    const cosmos_handle scaled = change(ctx, back, horizontal, half, ARRAY_SIZE(half));
    OK(cosmos_v1_release(ctx, back));
    endpoints(ctx, scaled, 0, 0, 8);
    endpoints(ctx, scaled, 1, 20, 20);
    const cosmos_handle a = change(ctx, scaled, horizontal, unit, ARRAY_SIZE(unit));
    OK(cosmos_v1_release(ctx, scaled));
    const cosmos_handle b = project(ctx, rect(ctx, 4, 8, 8, 10));
    OK(cosmos_v1_intersection(ctx, a, a, &self));
    OK(cosmos_v1_intersection(ctx, a, b, &common));
    OK(cosmos_v1_union(ctx, b, a, &combined));
    cosmos_handle out = 93;
    STATUS(cosmos_v1_difference(ctx, a, b, &out), COSMOS_BAD_HANDLE);
    CHECK(out == 93);
    STATUS(cosmos_v1_xor(ctx, a, b, &out), COSMOS_BAD_HANDLE);
    CHECK(out == 93);
    OK(cosmos_v1_release(ctx, a));
    OK(cosmos_v1_release(ctx, b));
    count_rows(ctx, self, 2);
    endpoints(ctx, self, 0, 0, 4);
    endpoints(ctx, self, 1, 10, 10);
    count_rows(ctx, common, 1);
    endpoints(ctx, common, 0, 4, 4);
    count_rows(ctx, combined, 2);
    endpoints(ctx, combined, 0, 0, 8);
    endpoints(ctx, combined, 1, 10, 10);
    cosmos_projection_comparison result;
    OK(cosmos_v1_projection_compare_gap(ctx, common, combined, 0, &result));
    CHECK(result.has_pair == 1 && result.order == 0);
    OK(cosmos_v1_release(ctx, self));
    OK(cosmos_v1_release(ctx, common));
    cosmos_handle length;
    OK(cosmos_v1_measure(ctx, combined, 32, &length));
    OK(cosmos_v1_release(ctx, combined));
    cosmos_measure_interval info;
    uint32_t words[16];
    OK(cosmos_v1_measure_words(ctx, length, COSMOS_NANOMETRE, words, ARRAY_SIZE(words), &info));
    CHECK(info.lower_words == info.upper_words && info.fraction_bits < 224);
    const uint64_t bit = info.fraction_bits + 3;
    const uint32_t n = info.lower_words;
    CHECK(n == (bit / 32) + 1);
    for (uint32_t i = 0; i < n; ++i) {
        const uint32_t expected = i + 1 == n ? (UINT32_C(1) << (bit % 32)) : 0u;
        CHECK(words[i] == expected && words[i+n] == expected);
    }
    OK(cosmos_v1_release(ctx, length));
}

static void invalid_and_empty(cosmos_context *ctx) {
    const cosmos_handle source = disk3(ctx);
    const cosmos_handle a = project(ctx, rect(ctx, 0, 0, 1, 1));
    const cosmos_handle b = project(ctx, rect(ctx, 2, 2, 3, 3));
    const cosmos_rational zero[] = {{0,0,1},{0,0,1},{0,0,1},{0,0,1}};
    const cosmos_rational parallel[] = {{0,0,1},{1,1,1},{1,1,1},{0,0,1}};
    const cosmos_rational cross[] = {{0,0,1},{0,0,1},{1,1,1},{1,1,1}};
    const uint32_t ones[] = {1,1,1,1,1,1};
    const uint32_t unreduced[] = {1,1,2,2,1};
    cosmos_handle empty;
    OK(cosmos_v1_intersection(ctx, a, b, &empty));
    count_rows(ctx, empty, 0);
    reject_change(ctx, empty, parallel, ones, 6, COSMOS_BAD_ARGUMENT);
    reject_change(ctx, a, cross, ones, 6, COSMOS_BAD_ARGUMENT);
    reject_change(ctx, a, zero, ones, 4, COSMOS_BAD_ARGUMENT);
    reject_change(ctx, a, horizontal, unreduced, 5, COSMOS_BAD_ARGUMENT);
    reject_change(ctx, a, horizontal, ones, 4, COSMOS_BAD_ARGUMENT);
    reject_change(ctx, a, horizontal, ones, 6, COSMOS_BAD_ARGUMENT);
    reject_change(ctx, a, NULL, ones, 5, COSMOS_BAD_ARGUMENT);
    reject_change(ctx, a, horizontal, NULL, 5, COSMOS_BAD_ARGUMENT);
    reject_change(ctx, source, horizontal, unit, 5, COSMOS_BAD_HANDLE);
    reject_sets(ctx, a, source, COSMOS_BAD_HANDLE);
    STATUS(cosmos_v1_projection_reframe(ctx, a, horizontal, unit, 5, NULL), COSMOS_BAD_ARGUMENT);
    cosmos_cancel *stop;
    OK(cosmos_v1_cancel_open(&stop));
    OK(cosmos_v1_set_cancel(ctx, stop));
    const cosmos_handle other = change(ctx, empty, reversed, flipped, ARRAY_SIZE(flipped));
    count_rows(ctx, other, 0);
    reject_sets(ctx, empty, other, COSMOS_BAD_ARGUMENT);
    OK(cosmos_v1_cancel_request(stop));
    reject_change(ctx, a, horizontal, unit, 5, COSMOS_CANCELLED);
    reject_sets(ctx, a, b, COSMOS_CANCELLED);
    OK(cosmos_v1_set_cancel(ctx, NULL));
    OK(cosmos_v1_cancel_close(stop));
    OK(cosmos_v1_release(ctx, other));
    reject_change(ctx, other, horizontal, unit, 5, COSMOS_BAD_HANDLE);
    endpoints(ctx, a, 0, 0, 1);
    OK(cosmos_v1_release(ctx, empty));
    OK(cosmos_v1_release(ctx, a));
    OK(cosmos_v1_release(ctx, b));
    OK(cosmos_v1_release(ctx, source));
}

int main(void) {
    cosmos_context *ctx;
    OK(cosmos_v1_open(&ctx));
    assemble(ctx);
    invalid_and_empty(ctx);
    OK(cosmos_v1_close(ctx));
    puts("投影换帧、同帧闭并与普通交、量测及失败输出通过");
    return 0;
}
