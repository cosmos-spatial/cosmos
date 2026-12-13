#include "query-test.h"
#include <stddef.h>

_Static_assert(sizeof(cosmos_projection_comparison) == 8, "comparison size");
_Static_assert(offsetof(cosmos_projection_comparison, order) == 4, "order offset");

static cosmos_handle image(cosmos_context *ctx, cosmos_handle owner, uint32_t x, uint32_t y) {
    const cosmos_rational frame[4] = {{0,0,1}, {0,0,1}, {1,1,1}, {1,1,1}};
    const uint32_t words[] = {1,1,x,1,y,1};
    cosmos_handle result = 0;
    OK(cosmos_v1_project(ctx, owner, frame, words, ARRAY_SIZE(words), &result));
    OK(cosmos_v1_release(ctx, owner));
    CHECK(result);
    return result;
}

static cosmos_handle one(cosmos_context *ctx, int x, int y, uint32_t dx, uint32_t dy) {
    cosmos_handle input;
    OK(cosmos_v1_point(ctx, (cosmos_point){x,y}, &input));
    return image(ctx, input, dx, dy);
}

static void compare(cosmos_context *ctx, cosmos_handle a, cosmos_handle b,
                    uint64_t threshold, uint32_t has_pair, int order) {
    cosmos_projection_comparison result = {91,92};
    OK(cosmos_v1_projection_compare_gap(ctx, a, b, threshold, &result));
    CHECK(result.has_pair == has_pair && result.order == order);
}

static void reject(cosmos_context *ctx, cosmos_handle a, cosmos_handle b, cosmos_status error) {
    cosmos_projection_comparison result = {91,92};
    cosmos_handle out = 93;
    STATUS(cosmos_v1_projection_compare_gap(ctx, a, b, 0, &result), error);
    STATUS(cosmos_v1_projection_closest_span(ctx, a, b, &out), error);
    CHECK(result.has_pair == 91 && result.order == 92 && out == 93);
}

static cosmos_handle span(cosmos_context *ctx, cosmos_handle a, cosmos_handle b) {
    cosmos_handle out = 0;
    OK(cosmos_v1_projection_closest_span(ctx, a, b, &out));
    CHECK(out && out != a && out != b);
    return out;
}

static void check_row(cosmos_context *ctx, cosmos_handle h, int lo, int hi) {
    cosmos_projection_info info;
    cosmos_projection_interval row;
    OK(cosmos_v1_projection_info(ctx, h, &info));
    CHECK(info.count == 1);
    CHECK(rational_integer(ctx, info.frame[2]) == 3 && rational_integer(ctx, info.frame[3]) == 4);
    OK(cosmos_v1_projection_interval(ctx, h, 0, &row));
    CHECK(row.is_point == (uint32_t)(lo == hi));
    CHECK(rational_integer(ctx, row.endpoints[0]) == lo);
    CHECK(rational_integer(ctx, row.endpoints[1]) == hi);
    OK(cosmos_v1_release(ctx, h));
}

/* (-6,-8) 和 (6,8) 的参数为 ±2，(4,-3) 的参数为 0。每单位参数为 5 nm。 */
static void tied(cosmos_context *ctx) {
    const cosmos_point ends[] = {{6,8}, {-6,-8}};
    cosmos_handle set, length;
    OK(cosmos_v1_point_set(ctx, ends, ARRAY_SIZE(ends), &set));
    const cosmos_handle a = image(ctx, set, 3, 4);
    const cosmos_handle b = one(ctx, 4, -3, 3, 4);
    compare(ctx, a, b, 9, 1, 1);
    compare(ctx, b, a, 10, 1, 0);
    compare(ctx, a, b, 11, 1, -1);
    compare(ctx, a, b, UINT64_MAX, 1, -1);
    compare(ctx, a, a, 0, 1, 0);
    const cosmos_handle ab = span(ctx, a, b);
    const cosmos_handle ba = span(ctx, b, a);
    const cosmos_handle aa = span(ctx, a, a);
    OK(cosmos_v1_release(ctx, a));
    reject(ctx, b, a, COSMOS_BAD_HANDLE);
    OK(cosmos_v1_release(ctx, b));

    OK(cosmos_v1_measure(ctx, ab, 32, &length));
    check_row(ctx, ab, -2, 0);
    check_row(ctx, ba, -2, 0);
    check_row(ctx, aa, -2, -2);
    cosmos_measure_interval info;
    uint32_t words[16] = {0};
    OK(cosmos_v1_measure_words(ctx, length, COSMOS_NANOMETRE, words, ARRAY_SIZE(words), &info));
    CHECK(info.fraction_bits >= 32 && info.fraction_bits < 224);
    const uint64_t k = info.fraction_bits / 32;
    const uint64_t scaled = UINT64_C(10) << (info.fraction_bits % 32);
    const uint32_t n = info.lower_words;
    CHECK(n == info.upper_words && n == k + (scaled >> 32 ? 2 : 1));
    for (uint32_t i = 0; i < n; ++i) {
        const uint32_t part = i < k ? 0u : (i == k ? (uint32_t)scaled : (uint32_t)(scaled >> 32));
        CHECK(words[i] == part && words[i+n] == part);
    }
    OK(cosmos_v1_release(ctx, length));
}

static void empty_and_errors(cosmos_context *ctx) {
    const cosmos_handle square = rect(ctx, 1, 1, 2, 2);
    cosmos_handle empty;
    OK(cosmos_v1_difference(ctx, square, square, &empty));
    const cosmos_handle a = image(ctx, empty, 3, 4);
    const cosmos_handle b = one(ctx, 2, 1, 3, 4);
    const cosmos_handle scaled = one(ctx, 2, 1, 6, 8);
    reject(ctx, a, scaled, COSMOS_BAD_ARGUMENT);
    reject(ctx, scaled, b, COSMOS_BAD_ARGUMENT);
    reject(ctx, square, b, COSMOS_BAD_HANDLE);
    STATUS(cosmos_v1_projection_compare_gap(ctx, a, b, 0, NULL), COSMOS_BAD_ARGUMENT);
    STATUS(cosmos_v1_projection_closest_span(ctx, a, b, NULL), COSMOS_BAD_ARGUMENT);
    cosmos_context *other;
    OK(cosmos_v1_open(&other));
    const cosmos_handle foreign = one(other, 2, 1, 3, 4);
    reject(ctx, b, foreign, COSMOS_BAD_HANDLE);
    OK(cosmos_v1_close(other));

    cosmos_cancel *source;
    OK(cosmos_v1_cancel_open(&source));
    OK(cosmos_v1_set_cancel(ctx, source));
    compare(ctx, a, b, 0, 0, 0);
    compare(ctx, b, a, UINT64_MAX, 0, 0);
    const cosmos_handle result = span(ctx, a, b);
    OK(cosmos_v1_cancel_request(source));
    reject(ctx, b, b, COSMOS_CANCELLED);
    reject(ctx, a, square, COSMOS_CANCELLED);
    OK(cosmos_v1_set_cancel(ctx, NULL));
    OK(cosmos_v1_cancel_close(source));
    OK(cosmos_v1_release(ctx, square));
    OK(cosmos_v1_release(ctx, a));
    OK(cosmos_v1_release(ctx, scaled));
    cosmos_projection_info info;
    OK(cosmos_v1_projection_info(ctx, result, &info));
    CHECK(!info.count);
    compare(ctx, result, b, 1, 0, 0);
    OK(cosmos_v1_release(ctx, result));
    OK(cosmos_v1_release(ctx, b));
}

/* 圆盘半径 3，点的足点距圆心 6√2。间距 6√2 - 3 严格夹在 5 和 6 之间。 */
static void curved(cosmos_context *ctx) {
    const cosmos_handle a = image(ctx, disk3(ctx), 1, 1);
    const cosmos_handle b = one(ctx, 6, 6, 1, 1);
    compare(ctx, a, b, 5, 1, 1);
    compare(ctx, a, b, 6, 1, -1);
    const cosmos_handle result = span(ctx, a, b);
    compare(ctx, result, a, 0, 1, 0);
    compare(ctx, result, b, 0, 1, 0);
    OK(cosmos_v1_release(ctx, a));
    OK(cosmos_v1_release(ctx, b));
    cosmos_projection_interval row;
    OK(cosmos_v1_projection_interval(ctx, result, 0, &row));
    CHECK(!row.is_point && rational_integer(ctx, row.endpoints[1]) == 6);
    OK(cosmos_v1_release(ctx, result));
}

/* 只剩一份投影，补满其他槽位。比较不占槽，失败的段构造不会消耗输入。 */
static void full(cosmos_context *ctx) {
    const cosmos_handle a = one(ctx, 3, 4, 3, 4);
    cosmos_handle latest = 0, result = 91;
    for (uint32_t i = 1; i < COSMOS_MAX_OBJECTS; ++i) {
        OK(cosmos_v1_point(ctx, (cosmos_point){0,0}, &latest));
    }
    compare(ctx, a, a, 0, 1, 0);
    STATUS(cosmos_v1_projection_closest_span(ctx, a, a, &result), COSMOS_LIMIT);
    CHECK(result == 91);
    OK(cosmos_v1_release(ctx, latest));
    check_row(ctx, span(ctx, a, a), 1, 1);
    OK(cosmos_v1_release(ctx, a));
}

int main(void) {
    cosmos_context *ctx;
    OK(cosmos_v1_open(&ctx));
    tied(ctx);
    empty_and_errors(ctx);
    curved(ctx);
    full(ctx);
    OK(cosmos_v1_close(ctx));
    puts("同帧投影净距、最近段、独立读回与失败输出通过");
    return 0;
}
