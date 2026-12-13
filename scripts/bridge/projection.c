#include "query-test.h"

static const cosmos_rational horizontal[4] = {{0,0,1}, {0,0,1}, {1,1,1}, {0,0,1}};
static const cosmos_rational vertical[4] = {{0,0,1}, {0,0,1}, {0,0,1}, {1,1,1}};
static const uint32_t words[5] = {1,1,1,1,1};

static cosmos_handle project(cosmos_context *ctx, cosmos_handle h, const cosmos_rational *frame) {
    cosmos_handle out = 0;
    OK(cosmos_v1_project(ctx, h, frame, words, ARRAY_SIZE(words), &out));
    CHECK(out != 0);
    return out;
}

static void reject(cosmos_context *ctx, cosmos_handle h, cosmos_status error) {
    cosmos_handle out = 12345;
    STATUS(cosmos_v1_project(ctx, h, horizontal, words, ARRAY_SIZE(words), &out), error);
    CHECK(out == 12345);
}

/* 消费投影时输入持有者可以已经释放，标量只借自本投影。 */
static void check(cosmos_context *ctx, cosmos_handle h, int axis, const int (*endpoints)[2], uint32_t count) {
    cosmos_projection_info info;
    OK(cosmos_v1_projection_info(ctx, h, &info));
    CHECK(info.count == count);
    for (int i = 0; i < 4; ++i) CHECK(rational_integer(ctx, info.frame[i]) == (i == axis + 2));
    cosmos_projection_interval row;
    for (uint32_t i = 0; i < count; ++i) {
        OK(cosmos_v1_projection_interval(ctx, h, i, &row));
        CHECK(row.is_point == (uint32_t)(endpoints[i][0] == endpoints[i][1]));
        for (int j = 0; j < 2; ++j) CHECK(rational_integer(ctx, row.endpoints[j]) == endpoints[i][j]);
    }
    row.is_point = 93;
    STATUS(cosmos_v1_projection_interval(ctx, h, count, &row), COSMOS_RANGE);
    CHECK(row.is_point == 93);
    OK(cosmos_v1_release(ctx, h));
}

static void points(cosmos_context *ctx) {
    const cosmos_point p[] = {{-7,4}, {11,6}, {-7,-19}, {11,6}};
    cosmos_handle one, set;
    OK(cosmos_v1_point(ctx, p[0], &one));
    const cosmos_handle a = project(ctx, one, horizontal);
    OK(cosmos_v1_release(ctx, one));
    reject(ctx, one, COSMOS_BAD_HANDLE);
    reject(ctx, a, COSMOS_BAD_HANDLE);
    OK(cosmos_v1_point_set(ctx, p, ARRAY_SIZE(p), &set));
    const cosmos_handle b = project(ctx, set, horizontal);
    OK(cosmos_v1_release(ctx, set));
    const int expected[][2] = {{-7,-7}, {11,11}};
    check(ctx, a, 0, expected, 1);
    check(ctx, b, 0, expected, 2);
}

static cosmos_handle three(cosmos_context *ctx, cosmos_handle a, cosmos_handle b, cosmos_handle c) {
    const cosmos_handle input[] = {a,b,c};
    cosmos_handle result;
    OK(cosmos_v1_boolean_many(ctx, COSMOS_UNION, input, ARRAY_SIZE(input), &result));
    for (uint32_t i = 0; i < ARRAY_SIZE(input); ++i) OK(cosmos_v1_release(ctx, input[i]));
    return result;
}

/* 仅计合并后的轴向支撑。以实际小数位数逐字核验两端整数真值。 */
static void length(cosmos_context *ctx, cosmos_handle image, uint32_t expected) {
    cosmos_handle value, cancelled = 45678;
    OK(cosmos_v1_measure(ctx, image, 32, &value));
    cosmos_cancel *stop;
    OK(cosmos_v1_cancel_open(&stop));
    OK(cosmos_v1_set_cancel(ctx, stop));
    OK(cosmos_v1_cancel_request(stop));
    STATUS(cosmos_v1_measure(ctx, image, 32, &cancelled), COSMOS_CANCELLED);
    CHECK(cancelled == 45678);
    OK(cosmos_v1_set_cancel(ctx, NULL));
    OK(cosmos_v1_cancel_close(stop));
    OK(cosmos_v1_release(ctx, image));
    cosmos_measure_interval info = {0};
    info.requested_width_bits = 81;
    STATUS(cosmos_v1_measure_words(ctx, value, COSMOS_SQUARE_NANOMETRE, NULL, 0, &info), COSMOS_RANGE);
    CHECK(info.requested_width_bits == 81);
    OK(cosmos_v1_measure_words(ctx, value, COSMOS_NANOMETRE, NULL, 0, &info));
    CHECK(info.requested_width_bits == 32 && info.unit == COSMOS_NANOMETRE);
    CHECK(info.lower_words == info.upper_words && info.lower_words <= 8);
    if (!expected) {
        CHECK(!info.lower_words);
    } else {
        uint32_t buffer[16] = {12345};
        const uint32_t n = info.lower_words;
        CHECK(info.fraction_bits >= 32 && info.fraction_bits < 224);
        CHECK(n >= 1);
        info.requested_width_bits = 81;
        STATUS(cosmos_v1_measure_words(ctx, value, COSMOS_NANOMETRE, buffer, n * 2 - 1, &info), COSMOS_RANGE);
        CHECK(info.requested_width_bits == 81 && buffer[0] == 12345);
        OK(cosmos_v1_measure_words(ctx, value, COSMOS_NANOMETRE, buffer, n * 2, &info));
        CHECK(info.lower_words == n && info.upper_words == n);
        const uint64_t limb = (uint64_t)expected << (info.fraction_bits % 32);
        const uint64_t k = info.fraction_bits / 32;
        CHECK(n == k + ((limb >> 32) ? 2 : 1));
        for (uint32_t i = 0; i < n; ++i) {
            const uint32_t part = i < k ? 0u : (i == k ? (uint32_t)limb : (uint32_t)(limb >> 32));
            CHECK(buffer[i] == part && buffer[i+n] == part);
        }
    }
    OK(cosmos_v1_release(ctx, value));
}

static void projection_length(cosmos_context *ctx) {
    const cosmos_handle input = three(ctx, rect(ctx,0,0,4,2), rect(ctx,2,3,6,5), rect(ctx,10,0,13,2));
    const cosmos_handle image = project(ctx, input, horizontal);
    OK(cosmos_v1_release(ctx, input));
    length(ctx, image, 9);
    cosmos_handle point;
    const cosmos_point at = {9,1};
    OK(cosmos_v1_point(ctx, at, &point));
    const cosmos_handle only = project(ctx, point, vertical);
    OK(cosmos_v1_release(ctx, point));
    length(ctx, only, 0);
}

static void ordinary(cosmos_context *ctx) {
    const cosmos_handle a = three(ctx, rect(ctx,0,0,4,4), rect(ctx,10,0,12,2), rect(ctx,20,0,22,2));
    const cosmos_handle b = three(ctx, rect(ctx,2,2,6,6), rect(ctx,12,0,14,2), rect(ctx,22,2,24,4));
    cosmos_handle report, parts[3];
    OK(cosmos_v1_intersection_all(ctx, a, b, &report));
    OK(cosmos_v1_release(ctx, a));
    OK(cosmos_v1_release(ctx, b));

    cosmos_cancel *stop;
    OK(cosmos_v1_cancel_open(&stop));
    OK(cosmos_v1_set_cancel(ctx, stop));
    const cosmos_handle x = project(ctx, report, horizontal);
    OK(cosmos_v1_cancel_request(stop));
    reject(ctx, report, COSMOS_CANCELLED);
    OK(cosmos_v1_set_cancel(ctx, NULL));
    OK(cosmos_v1_cancel_close(stop));
    const cosmos_handle y = project(ctx, report, vertical);
    OK(cosmos_v1_take_parts(ctx, report, parts));
    reject(ctx, report, COSMOS_BAD_HANDLE);

    const int along_x[][2] = {{2,4}, {12,12}, {22,22}};
    const int along_y[][2] = {{0,4}};
    for (int i = 0; i < 3; ++i) {
        const cosmos_handle sub = project(ctx, parts[i], horizontal);
        OK(cosmos_v1_release(ctx, parts[i]));
        check(ctx, sub, 0, &along_x[i], 1);
    }
    check(ctx, x, 0, along_x, 3);
    check(ctx, y, 1, along_y, 1);
}

static void wires(cosmos_context *ctx) {
    const cosmos_fragment edges[] = {
        {{0,4},{20,4},{0,0},COSMOS_SEGMENT},
        {{8,4},{2,4},{0,0},COSMOS_SEGMENT},
        {{12,3},{12,6},{0,0},COSMOS_SEGMENT},
        {{18,4},{18,10},{0,0},COSMOS_SEGMENT}
    };
    const cosmos_exact_contour lines[] = {{0,1,COSMOS_CONTOUR_OPEN}, {1,1,COSMOS_CONTOUR_OPEN},
        {2,1,COSMOS_CONTOUR_OPEN}};
    cosmos_handle a, b, report, parts[3];
    OK(cosmos_v1_wire(ctx, edges, 1, lines, 1, &a));
    OK(cosmos_v1_wire(ctx, edges+1, 3, lines, 3, &b));
    OK(cosmos_v1_intersection_all(ctx, a, b, &report));
    OK(cosmos_v1_release(ctx, b));
    const cosmos_handle x = project(ctx, report, horizontal);
    const cosmos_handle y = project(ctx, report, vertical);
    OK(cosmos_v1_take_parts(ctx, report, parts));
    CHECK(parts[0] == 0);
    const cosmos_handle isolated = project(ctx, parts[2], horizontal);
    OK(cosmos_v1_release(ctx, parts[1]));
    OK(cosmos_v1_release(ctx, parts[2]));
    const int along_x[][2] = {{2,8}, {12,12}, {18,18}};
    const int along_y[][2] = {{4,4}};
    check(ctx, isolated, 0, &along_x[1], 2);
    check(ctx, x, 0, along_x, 3);
    check(ctx, y, 1, along_y, 1);

    const cosmos_handle board = rect(ctx, 3, 2, 9, 7);
    OK(cosmos_v1_intersection_all(ctx, a, board, &report));
    OK(cosmos_v1_release(ctx, a));
    OK(cosmos_v1_release(ctx, board));
    const cosmos_handle clip = project(ctx, report, horizontal);
    OK(cosmos_v1_take_parts(ctx, report, parts));
    const cosmos_handle empty = project(ctx, parts[2], horizontal);
    OK(cosmos_v1_release(ctx, parts[1]));
    OK(cosmos_v1_release(ctx, parts[2]));
    const int range[][2] = {{3,9}};
    check(ctx, clip, 0, range, 1);
    check(ctx, empty, 0, NULL, 0);
}

static void errors(cosmos_context *ctx) {
    const cosmos_handle disk = disk3(ctx);
    cosmos_handle report, algebraic, contact, parts[3];
    OK(cosmos_v1_inset_all(ctx, disk, 1, &report));
    reject(ctx, report, COSMOS_BAD_HANDLE);
    OK(cosmos_v1_take_parts(ctx, report, parts));
    for (int i = 0; i < 3; ++i) {
        reject(ctx, parts[i], COSMOS_BAD_HANDLE);
        OK(cosmos_v1_release(ctx, parts[i]));
    }
    OK(cosmos_v1_offset(ctx, disk, 1, &algebraic));
    reject(ctx, algebraic, COSMOS_BAD_HANDLE);
    OK(cosmos_v1_release(ctx, algebraic));
    OK(cosmos_v1_intersection_all(ctx, disk, disk, &contact));
    OK(cosmos_v1_release(ctx, disk));
    const cosmos_rational zero[] = {{0,0,1}, {0,0,1}, {0,0,1}, {0,0,1}};
    cosmos_handle out = 12345;
    STATUS(cosmos_v1_project(ctx, contact, horizontal, words, 4, &out), COSMOS_BAD_ARGUMENT);
    CHECK(out == 12345);
    STATUS(cosmos_v1_project(ctx, contact, zero, words, 4, &out), COSMOS_BAD_ARGUMENT);
    CHECK(out == 12345);
    OK(cosmos_v1_take_parts(ctx, contact, parts));
    OK(cosmos_v1_release(ctx, parts[0]));
    for (int i = 1; i <= 2; ++i) {
        const cosmos_handle empty = project(ctx, parts[i], horizontal);
        length(ctx, project(ctx, parts[i], vertical), 0);
        OK(cosmos_v1_release(ctx, parts[i]));
        check(ctx, empty, 0, NULL, 0);
    }
}

int main(void) {
    cosmos_context *ctx;
    OK(cosmos_v1_open(&ctx));
    projection_length(ctx);
    points(ctx);
    ordinary(ctx);
    wires(ctx);
    errors(ctx);
    OK(cosmos_v1_close(ctx));
    puts("单点、点集、普通交和两类支撑普通交的整份与分项投影及占用总长通过");
    return 0;
}
