#include "cosmos.h"
#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>

_Static_assert(sizeof(cosmos_point) == 8, "cosmos_point");
_Static_assert(sizeof(cosmos_fragment) == 28 && offsetof(cosmos_fragment, kind) == 24, "cosmos_fragment");
_Static_assert(sizeof(cosmos_contour) == 8, "cosmos_contour");
_Static_assert(sizeof(cosmos_grid) == 24 && offsetof(cosmos_grid, pitch_nm) == 16, "cosmos_grid");
_Static_assert(sizeof(cosmos_grid_counts) == 16, "cosmos_grid_counts");
_Static_assert(sizeof(cosmos_grid_point) == 40 && offsetof(cosmos_grid_point, flags) == 32, "cosmos_grid_point");
_Static_assert(sizeof(cosmos_grid_edge) == 80 && offsetof(cosmos_grid_edge, kind) == 72, "cosmos_grid_edge");

#define CHECK(condition) do { \
    if (!(condition)) { \
        fprintf(stderr, "smoke.c:%d: %s\n", __LINE__, #condition); \
        exit(1); \
    } \
} while (0)
#define STATUS(call, expected) do { \
    cosmos_status actual = (call); \
    if (actual != (expected)) { \
        fprintf(stderr, "smoke.c:%d: %s returned %u, expected %u\n", \
            __LINE__, #call, actual, (unsigned)(expected)); \
        exit(1); \
    } \
} while (0)
#define OK(call) STATUS(call, COSMOS_OK)

static cosmos_handle rectangle(cosmos_context *ctx, int x, int y, int u, int v) {
    cosmos_handle result = 0;
    OK(cosmos_v1_rectangle(ctx, (cosmos_point){x, y}, (cosmos_point){u, v}, &result));
    CHECK(result != 0);
    return result;
}

static void compare(cosmos_context *ctx, cosmos_handle distance, uint64_t nm, int expected) {
    int32_t order = 77;
    OK(cosmos_v1_compare_distance(ctx, distance, nm, &order));
    CHECK(order == expected);
}

static void exact_gap(cosmos_context *ctx, cosmos_handle a, cosmos_handle b, uint64_t nm) {
    cosmos_handle distance;
    OK(cosmos_v1_distance(ctx, a, b, &distance));
    CHECK(distance != 0);
    if (nm > 0) compare(ctx, distance, nm - 1, 1);
    compare(ctx, distance, nm, 0);
    compare(ctx, distance, nm + 1, -1);
    OK(cosmos_v1_release(ctx, distance));
}

static void booleans(cosmos_context *ctx) {
    cosmos_handle a = rectangle(ctx, 0, 0, 10, 10);
    cosmos_handle b = rectangle(ctx, 5, 0, 15, 10);
    cosmos_handle far = rectangle(ctx, 20, 0, 30, 10);
    cosmos_handle middle = rectangle(ctx, 7, 3, 8, 4);
    cosmos_handle joined, common, cut, exclusive, empty;
    OK(cosmos_v1_union(ctx, a, b, &joined));
    OK(cosmos_v1_intersection(ctx, a, b, &common));
    OK(cosmos_v1_difference(ctx, a, b, &cut));
    OK(cosmos_v1_xor(ctx, a, b, &exclusive));
    OK(cosmos_v1_release(ctx, a));
    OK(cosmos_v1_release(ctx, b));
    exact_gap(ctx, joined, far, 5);
    exact_gap(ctx, common, far, 10);
    exact_gap(ctx, cut, far, 15);
    exact_gap(ctx, exclusive, middle, 2);
    exact_gap(ctx, joined, middle, 0);

    OK(cosmos_v1_difference(ctx, joined, joined, &empty));
    CHECK(empty != 0);
    cosmos_handle distance = 99;
    OK(cosmos_v1_distance(ctx, empty, far, &distance));
    CHECK(distance == 0);
    cosmos_handle grid;
    cosmos_grid_counts size;
    OK(cosmos_v1_export_grid(ctx, empty, (cosmos_grid){0, 0, 1, 0}, &grid));
    OK(cosmos_v1_grid_size(ctx, grid, &size));
    CHECK(size.points == 0 && size.edges == 0);
    OK(cosmos_v1_grid_points(ctx, grid, 0, 0, NULL));
    OK(cosmos_v1_grid_edges(ctx, grid, 0, 0, NULL));
    puts("booleans, chained distance, and empty results passed");
}

static void arcs_and_grid(cosmos_context *ctx) {
    cosmos_fragment fragments[2] = {
        {{5, 0}, {-5, 0}, {0, 0}, COSMOS_ARC_CCW},
        {{-5, 0}, {5, 0}, {0, 0}, COSMOS_ARC_CCW}
    };
    const cosmos_contour contour = {0, 2};
    cosmos_handle circle;
    OK(cosmos_v1_region(ctx, fragments, 2, &contour, 1, &circle));
    fragments[0].kind = 99;
    cosmos_handle untouched = 99;
    STATUS(cosmos_v1_region(ctx, fragments, 2, &contour, 1, &untouched), COSMOS_BAD_ARGUMENT);
    CHECK(untouched == 99);
    STATUS(cosmos_v1_region(ctx, fragments, 2, &(cosmos_contour){1, 1}, 1, &untouched),
        COSMOS_BAD_ARGUMENT);
    CHECK(untouched == 99);
    cosmos_handle far = rectangle(ctx, 9, -1, 10, 1);
    exact_gap(ctx, circle, far, 4);
    cosmos_handle clip = rectangle(ctx, -6, 0, 6, 6);
    cosmos_handle semicircle;
    OK(cosmos_v1_intersection(ctx, circle, clip, &semicircle));
    OK(cosmos_v1_release(ctx, clip));
    cosmos_handle grid, off_grid;
    OK(cosmos_v1_export_grid(ctx, circle, (cosmos_grid){0, 0, 1, 0}, &grid));
    OK(cosmos_v1_export_grid(ctx, circle, (cosmos_grid){1, 0, 2, 0}, &off_grid));
    OK(cosmos_v1_release(ctx, circle));
    exact_gap(ctx, semicircle, far, 4);
    cosmos_grid_counts size;
    OK(cosmos_v1_grid_size(ctx, grid, &size));
    CHECK(size.points == 2 && size.edges == 2);
    cosmos_grid_point points[2];
    cosmos_grid_edge edges[2];
    OK(cosmos_v1_grid_points(ctx, grid, 0, 1, &points[0]));
    OK(cosmos_v1_grid_points(ctx, grid, 1, 1, &points[1]));
    CHECK(points[0].x + points[1].x == 0);
    CHECK(llabs(points[0].x) == 5 && points[0].y == 0 && points[1].y == 0);
    CHECK(points[0].exact_point != points[1].exact_point);
    OK(cosmos_v1_grid_edges(ctx, grid, 0, 2, edges));
    for (int i = 0; i < 2; ++i) {
        CHECK(edges[i].kind == COSMOS_ARC_CCW && edges[i].flags == COSMOS_GRID_CIRCLE_COMPATIBLE);
        CHECK(edges[i].center_x == 0 && edges[i].center_y == 0 && edges[i].radius == 5);
        CHECK(edges[i].next == (uint64_t)(1 - i) && edges[i].left != edges[i].right);
        CHECK(edges[i].end == edges[1 - i].start);
    }
    OK(cosmos_v1_grid_edges(ctx, off_grid, 0, 2, edges));
    CHECK((edges[0].flags & COSMOS_GRID_CIRCLE_COMPATIBLE) == 0 ||
        (edges[1].flags & COSMOS_GRID_CIRCLE_COMPATIBLE) == 0);

    cosmos_handle clipped_grid;
    OK(cosmos_v1_export_grid(ctx, semicircle, (cosmos_grid){0, 0, 1, 0}, &clipped_grid));
    OK(cosmos_v1_release(ctx, semicircle));
    OK(cosmos_v1_grid_size(ctx, clipped_grid, &size));
    CHECK(size.points == 2 && size.edges == 2);
    OK(cosmos_v1_grid_points(ctx, clipped_grid, 0, 2, points));
    OK(cosmos_v1_grid_edges(ctx, clipped_grid, 0, 2, edges));
    const cosmos_grid_edge arc = edges[edges[0].kind == COSMOS_ARC_CCW ? 0 : 1];
    const cosmos_grid_edge chord = edges[edges[0].kind == COSMOS_SEGMENT ? 0 : 1];
    CHECK(arc.kind == COSMOS_ARC_CCW && arc.flags == COSMOS_GRID_CIRCLE_COMPATIBLE);
    CHECK(arc.center_x == 0 && arc.center_y == 0 && arc.radius == 5);
    CHECK(chord.kind == COSMOS_SEGMENT && chord.flags == 0);
    CHECK(arc.start < size.points && arc.end < size.points);
    CHECK(arc.start == chord.end && arc.end == chord.start);
    CHECK(points[arc.start].x == 5 && points[arc.start].y == 0);
    CHECK(points[arc.end].x == -5 && points[arc.end].y == 0);

    cosmos_grid_edge sentinel = {0};
    sentinel.radius = 999;
    STATUS(cosmos_v1_grid_edges(ctx, grid, 2, 1, &sentinel), COSMOS_RANGE);
    CHECK(sentinel.radius == 999);
    STATUS(cosmos_v1_grid_edges(ctx, grid, UINT64_MAX, 1, &sentinel), COSMOS_RANGE);
    CHECK(sentinel.radius == 999);
    STATUS(cosmos_v1_grid_edges(ctx, grid, 0, 1, NULL), COSMOS_BAD_ARGUMENT);
    STATUS(cosmos_v1_grid_edges(ctx, grid, 0, COSMOS_MAX_GRID_BATCH + 1, NULL), COSMOS_LIMIT);

    cosmos_handle small = rectangle(ctx, 0, 0, 1, 1);
    cosmos_handle diagonal = rectangle(ctx, 2, 2, 3, 3);
    cosmos_handle distance;
    OK(cosmos_v1_distance(ctx, small, diagonal, &distance));
    compare(ctx, distance, 1, 1);
    compare(ctx, distance, 2, -1);
    compare(ctx, distance, UINT64_MAX, -1);
    OK(cosmos_v1_export_grid(ctx, small, (cosmos_grid){0, 0, 10, 0}, &grid));
    OK(cosmos_v1_grid_points(ctx, grid, 0, 1, points));
    OK(cosmos_v1_grid_edges(ctx, grid, 0, 1, edges));
    CHECK(points[0].x == 0 && points[0].y == 0 && points[0].flags == COSMOS_GRID_MERGED);
    CHECK(edges[0].kind == COSMOS_SEGMENT && edges[0].flags == COSMOS_GRID_COLLAPSED);
    puts("analytical arcs, arc boolean chain, nonintegral distance, and grid flags passed");
}

static void handles_and_failures(cosmos_context *ctx) {
    cosmos_context *other;
    OK(cosmos_v1_open(&other));
    cosmos_handle a = rectangle(ctx, 0, 0, 1, 1);
    cosmos_handle b = rectangle(other, 0, 0, 1, 1);
    cosmos_handle out = 99;
    STATUS(cosmos_v1_union(ctx, a, b, &out), COSMOS_BAD_HANDLE);
    CHECK(out == 99);
    OK(cosmos_v1_release(ctx, a));
    STATUS(cosmos_v1_release(ctx, a), COSMOS_BAD_HANDLE);
    cosmos_handle replacement = rectangle(ctx, 0, 0, 1, 1);
    CHECK(replacement != a);
    STATUS(cosmos_v1_union(ctx, a, replacement, &out), COSMOS_BAD_HANDLE);
    CHECK(out == 99);
    int32_t order = 77;
    STATUS(cosmos_v1_compare_distance(ctx, replacement, 1, &order), COSMOS_BAD_HANDLE);
    CHECK(order == 77);
    STATUS(cosmos_v1_export_grid(ctx, replacement, (cosmos_grid){0, 0, 0, 0}, &out), COSMOS_BAD_ARGUMENT);
    STATUS(cosmos_v1_rectangle(ctx, (cosmos_point){0, 0}, (cosmos_point){0, 1}, &out), COSMOS_BAD_ARGUMENT);
    STATUS(cosmos_v1_rectangle(ctx, (cosmos_point){0, 0}, (cosmos_point){1000000001, 1}, &out),
        COSMOS_COORDINATE_OUT_OF_RANGE);
    CHECK(out == 99);
    OK(cosmos_v1_close(other));
    puts("context identity, generation, type, and failure atomicity passed");
}

static void capacity(void) {
    cosmos_context *ctx;
    OK(cosmos_v1_open(&ctx));
    cosmos_handle first = 0;
    for (uint32_t i = 0; i < COSMOS_MAX_OBJECTS; ++i) {
        cosmos_handle out;
        OK(cosmos_v1_region(ctx, NULL, 0, NULL, 0, &out));
        if (i == 0) first = out;
    }
    cosmos_handle out = 99;
    STATUS(cosmos_v1_region(ctx, NULL, 0, NULL, 0, &out), COSMOS_LIMIT);
    CHECK(out == 99);
    OK(cosmos_v1_distance(ctx, first, first, &out));
    CHECK(out == 0);
    OK(cosmos_v1_release(ctx, first));
    OK(cosmos_v1_region(ctx, NULL, 0, NULL, 0, &out));
    CHECK(out != first && out != 0);
    OK(cosmos_v1_close(ctx));
    puts("bounded directory, full and reusable, passed");
}

int main(void) {
    CHECK(cosmos_v1_version() == COSMOS_ABI_VERSION);
    cosmos_context *ctx;
    OK(cosmos_v1_open(&ctx));
    booleans(ctx);
    arcs_and_grid(ctx);
    handles_and_failures(ctx);
    OK(cosmos_v1_close(ctx));
    capacity();
    return 0;
}
