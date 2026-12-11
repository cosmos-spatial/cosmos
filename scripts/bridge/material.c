#include "cosmos.h"
#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>

_Static_assert(sizeof(cosmos_point64) == 16 && offsetof(cosmos_point64, y) == 8, "cosmos_point64");

#define CHECK(condition) do { \
    if (!(condition)) { \
        fprintf(stderr, "material.c:%d: %s\n", __LINE__, #condition); \
        exit(1); \
    } \
} while (0)
#define STATUS(call, expected) do { \
    cosmos_status actual = (call); \
    if (actual != (expected)) { \
        fprintf(stderr, "material.c:%d: %s returned %u, expected %u\n", \
            __LINE__, #call, actual, (unsigned)(expected)); \
        exit(1); \
    } \
} while (0)
#define OK(call) STATUS(call, COSMOS_OK)

static cosmos_handle point(cosmos_context *ctx, int x, int y) {
    cosmos_handle handle;
    OK(cosmos_v1_point(ctx, (cosmos_point){x, y}, &handle));
    return handle;
}

static cosmos_handle rectangle(cosmos_context *ctx, int x, int y, int u, int v) {
    cosmos_handle handle;
    OK(cosmos_v1_rectangle(ctx, (cosmos_point){x, y}, (cosmos_point){u, v}, &handle));
    return handle;
}

static void gap(cosmos_context *ctx, cosmos_handle a, cosmos_handle b, uint64_t nm, int32_t expected) {
    cosmos_handle measurement = 0;
    int32_t order = 99;
    OK(cosmos_v1_distance(ctx, a, b, &measurement));
    CHECK(measurement != 0);
    OK(cosmos_v1_compare_distance(ctx, measurement, nm, &order));
    CHECK(order == expected);
    OK(cosmos_v1_release(ctx, measurement));
}

static void empty_gap(cosmos_context *ctx, cosmos_handle a, cosmos_handle b) {
    cosmos_handle measurement = 99;
    OK(cosmos_v1_distance(ctx, a, b, &measurement));
    CHECK(measurement == 0);
}

static void points_equal(cosmos_context *ctx, cosmos_handle set, const int *x, uint32_t count) {
    cosmos_point records[4];
    CHECK(count <= 4);
    OK(cosmos_v1_points(ctx, set, 0, count, records));
    OK(cosmos_v1_points(ctx, set, count, 0, NULL));
    records[0] = (cosmos_point){777, 888};
    STATUS(cosmos_v1_points(ctx, set, count, 1, records), COSMOS_RANGE);
    CHECK(records[0].x == 777 && records[0].y == 888);
    OK(cosmos_v1_points(ctx, set, 0, count, records));
    for (uint32_t i = 0; i < count; ++i) {
        CHECK(records[i].x == x[i] && records[i].y == 0);
    }
}

static void point_sets(cosmos_context *ctx) {
    cosmos_handle a, b, merged, common, cut, exclusive;
    OK(cosmos_v1_point_set(ctx, (cosmos_point[]){{4, 0}, {0, 0}, {-2, 0}, {4, 0}}, 4, &a));
    OK(cosmos_v1_point_set64(ctx, (cosmos_point64[]){{7, 0}, {0, 0}}, 2, &b));
    cosmos_handle unchanged = 99;
    STATUS(cosmos_v1_point_set64(ctx, &(cosmos_point64){INT64_MAX, 0}, 1, &unchanged),
        COSMOS_COORDINATE_OUT_OF_RANGE);
    CHECK(unchanged == 99);
    STATUS(cosmos_v1_point(ctx, (cosmos_point){1000000001, 0}, &unchanged), COSMOS_COORDINATE_OUT_OF_RANGE);
    CHECK(unchanged == 99);
    OK(cosmos_v1_union(ctx, a, b, &merged));
    OK(cosmos_v1_intersection(ctx, a, b, &common));
    OK(cosmos_v1_difference(ctx, a, b, &cut));
    OK(cosmos_v1_xor(ctx, a, b, &exclusive));
    OK(cosmos_v1_release(ctx, a));
    OK(cosmos_v1_release(ctx, b));
    points_equal(ctx, merged, (int[]){-2, 0, 4, 7}, 4);
    points_equal(ctx, common, (int[]){0}, 1);
    points_equal(ctx, cut, (int[]){-2, 4}, 2);
    points_equal(ctx, exclusive, (int[]){-2, 4, 7}, 3);

    cosmos_handle odd, radius, empty, witness;
    OK(cosmos_v1_buffer_diameter(ctx, common, 3, &odd));
    OK(cosmos_v1_buffer(ctx, common, 1, &radius));
    OK(cosmos_v1_buffer(ctx, common, 0, &empty));
    OK(cosmos_v1_release(ctx, common));
    witness = point(ctx, 3, 0);
    gap(ctx, odd, witness, 1, 1);
    gap(ctx, witness, odd, 2, -1);
    gap(ctx, radius, witness, 2, 0);
    empty_gap(ctx, empty, witness);
    STATUS(cosmos_v1_distance(ctx, empty, merged, &unchanged), COSMOS_BAD_HANDLE);
    CHECK(unchanged == 99);
    puts("点集四运算、排序去重、受检批读及奇数直径通过");
}

static cosmos_handle horizontal(cosmos_context *ctx, int left, int right) {
    cosmos_handle wire;
    const cosmos_fragment segment = {{left, 1}, {right, 1}, {0, 0}, COSMOS_SEGMENT};
    const cosmos_exact_contour contour = {0, 1, COSMOS_CONTOUR_OPEN};
    OK(cosmos_v1_wire(ctx, &segment, 1, &contour, 1, &wire));
    return wire;
}

static void wires(cosmos_context *ctx) {
    cosmos_handle a = horizontal(ctx, -2, 6);
    cosmos_handle b = horizontal(ctx, 2, 8);
    cosmos_handle area = rectangle(ctx, 0, 0, 4, 2);
    cosmos_handle left = point(ctx, -1, 1);
    cosmos_handle right = point(ctx, 8, 1);
    cosmos_handle middle = point(ctx, 3, 1);
    cosmos_handle above = point(ctx, 2, 3);
    cosmos_handle joined, common, cut, exclusive, clipped, kept, outside, buffered, empty;
    OK(cosmos_v1_union(ctx, a, b, &joined));
    OK(cosmos_v1_intersection(ctx, a, b, &common));
    OK(cosmos_v1_difference(ctx, a, b, &cut));
    OK(cosmos_v1_xor(ctx, a, b, &exclusive));
    OK(cosmos_v1_intersection(ctx, a, area, &clipped));
    OK(cosmos_v1_intersection(ctx, area, a, &kept));
    OK(cosmos_v1_difference(ctx, a, area, &outside));
    OK(cosmos_v1_buffer_diameter(ctx, a, 3, &buffered));
    OK(cosmos_v1_buffer(ctx, a, 0, &empty));
    cosmos_handle unchanged = 99;
    STATUS(cosmos_v1_difference(ctx, area, a, &unchanged), COSMOS_BAD_HANDLE);
    CHECK(unchanged == 99);
    OK(cosmos_v1_release(ctx, a));
    OK(cosmos_v1_release(ctx, b));
    OK(cosmos_v1_release(ctx, area));
    gap(ctx, joined, right, 0, 0);
    gap(ctx, common, left, 3, 0);
    gap(ctx, cut, left, 0, 0);
    gap(ctx, exclusive, middle, 1, 0);
    gap(ctx, clipped, left, 1, 0);
    gap(ctx, kept, left, 1, 0);
    gap(ctx, outside, left, 0, 0);
    gap(ctx, buffered, above, 0, 1);
    gap(ctx, above, buffered, 1, -1);
    empty_gap(ctx, empty, above);
    puts("整纳米线集四运算、线面裁剪及奇数直径通过");
}

static void fill(cosmos_context *ctx) {
    const cosmos_fragment square[8] = {
        {{0, 0}, {4, 0}, {0, 0}, COSMOS_SEGMENT}, {{4, 0}, {4, 4}, {0, 0}, COSMOS_SEGMENT},
        {{4, 4}, {0, 4}, {0, 0}, COSMOS_SEGMENT}, {{0, 4}, {0, 0}, {0, 0}, COSMOS_SEGMENT},
        {{0, 0}, {4, 0}, {0, 0}, COSMOS_SEGMENT}, {{4, 0}, {4, 4}, {0, 0}, COSMOS_SEGMENT},
        {{4, 4}, {0, 4}, {0, 0}, COSMOS_SEGMENT}, {{0, 4}, {0, 0}, {0, 0}, COSMOS_SEGMENT}
    };
    const cosmos_contour contours[2] = {{0, 4}, {4, 4}};
    cosmos_handle parity, winding;
    OK(cosmos_v1_fill(ctx, square, 8, contours, 2, COSMOS_FILL_EVEN_ODD, &parity));
    OK(cosmos_v1_fill(ctx, square, 8, contours, 2, COSMOS_FILL_NON_ZERO, &winding));
    cosmos_handle inside = point(ctx, 2, 2);
    empty_gap(ctx, parity, inside);
    gap(ctx, winding, inside, 0, 0);
    puts("交叠绕数的奇偶及非零填充通过");
}

static void materials(cosmos_context *ctx) {
    cosmos_handle source = rectangle(ctx, 0, 0, 10, 10);
    cosmos_handle large, small, ring, none, common, ordinary, inset, collapsed;
    cosmos_handle center = point(ctx, 5, 5);
    cosmos_handle far = point(ctx, 15, 5);
    OK(cosmos_v1_offset(ctx, source, 2, &large));
    OK(cosmos_v1_offset(ctx, source, 1, &small));
    OK(cosmos_v1_difference(ctx, large, source, &ring));
    OK(cosmos_v1_difference(ctx, source, large, &none));
    OK(cosmos_v1_intersection(ctx, large, small, &common));
    OK(cosmos_v1_inset(ctx, source, 2, &inset));
    OK(cosmos_v1_inset(ctx, source, 5, &collapsed));
    OK(cosmos_v1_release(ctx, source));
    gap(ctx, large, far, 3, 0);
    OK(cosmos_v1_as_region(ctx, large, &ordinary));
    CHECK(ordinary != 0);
    OK(cosmos_v1_release(ctx, large));
    gap(ctx, small, far, 4, 0);
    OK(cosmos_v1_release(ctx, small));
    gap(ctx, ordinary, far, 3, 0);
    gap(ctx, common, far, 4, 0);
    gap(ctx, ring, center, 5, 0);
    gap(ctx, inset, far, 7, 0);
    empty_gap(ctx, none, center);
    empty_gap(ctx, collapsed, center);

    const cosmos_fragment triangle[3] = {
        {{0, 0}, {5, 0}, {0, 0}, COSMOS_SEGMENT}, {{5, 0}, {0, 5}, {0, 0}, COSMOS_SEGMENT},
        {{0, 5}, {0, 0}, {0, 0}, COSMOS_SEGMENT}
    };
    cosmos_handle legacy, sloped;
    OK(cosmos_v1_region(ctx, triangle, 3, &(cosmos_contour){0, 3}, 1, &legacy));
    OK(cosmos_v1_offset(ctx, legacy, 1, &sloped));
    OK(cosmos_v1_release(ctx, legacy));
    ordinary = 99;
    OK(cosmos_v1_as_region(ctx, sloped, &ordinary));
    CHECK(ordinary == 0);
    puts("共享原料寿命、混合有序差、正则内缩及无损降域通过");
}

int main(void) {
    cosmos_context *ctx;
    OK(cosmos_v1_open(&ctx));
    point_sets(ctx);
    wires(ctx);
    fill(ctx);
    materials(ctx);
    OK(cosmos_v1_close(ctx));
    return 0;
}
