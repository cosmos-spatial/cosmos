#include "query-test.h"
#include <stddef.h>
#include <string.h>

typedef cosmos_region_relation matrix;
typedef cosmos_handle handle;
typedef cosmos_dimension cells[3][3];
_Static_assert(sizeof(matrix) == 68 && offsetof(matrix, intersection_dimension) == 36, "matrix layout");
_Static_assert(offsetof(matrix, intersects) == 40 && offsetof(matrix, overlaps) == 64, "predicate layout");

static matrix check(cosmos_context *ctx, handle a, handle b, const cells expected, int32_t dimension) {
    matrix m, t;
    OK(cosmos_v1_relate_regions(ctx, a, b, &m));
    OK(cosmos_v1_relate_regions(ctx, b, a, &t));
    for (uint32_t i = 0; i < 3; ++i) {
        for (uint32_t j = 0; j < 3; ++j) {
            CHECK(m.cells[i][j] == expected[i][j]);
            CHECK(t.cells[j][i] == expected[i][j]);
        }
    }
    CHECK(m.intersection_dimension == dimension && t.intersection_dimension == dimension);
    CHECK(m.intersects == (uint32_t)(dimension >= 0) && t.intersects == m.intersects);
    CHECK(m.touches == (uint32_t)(dimension == 0 || dimension == 1) && t.touches == m.touches);
    CHECK(m.covers == t.covered_by && m.covered_by == t.covers && m.same_set == t.same_set);
    CHECK(m.overlaps == t.overlaps && m.same_set == (uint32_t)(m.covers && m.covered_by));
    cosmos_dimension d = 99;
    OK(cosmos_v1_intersection_dimension(ctx, a, b, &d));
    CHECK(d == dimension);
    OK(cosmos_v1_intersection_dimension(ctx, b, a, &d));
    CHECK(d == dimension);
    handle report;
    cosmos_shape s;
    OK(cosmos_v1_intersection_all(ctx, a, b, &report));
    OK(cosmos_v1_shape(ctx, report, &s));
    CHECK(s.dimension == dimension);
    OK(cosmos_v1_release(ctx, report));
    return m;
}

static void rectangles(cosmos_context *ctx) {
    const handle a = rect(ctx, 0, 0, 10, 10);
    const handle corner = rect(ctx, 10, 10, 20, 20), side = rect(ctx, 10, 1, 15, 9);
    const handle far = rect(ctx, 11, 0, 16, 4), cross = rect(ctx, 4, 4, 12, 12);
    const handle flush = rect(ctx, 0, 1, 6, 9), inner = rect(ctx, 2, 2, 8, 8);
    const cells disjoint = {{-1,-1,2},{-1,-1,1},{2,1,2}};
    const cells at_point = {{-1,-1,2},{-1,0,1},{2,1,2}};
    const cells along_edge = {{-1,-1,2},{-1,1,1},{2,1,2}};
    const cells overlap = {{2,1,2},{1,0,1},{2,1,2}};
    const cells inside = {{2,1,2},{-1,-1,1},{-1,-1,2}};
    const cells touching_inside = {{2,1,2},{-1,1,1},{-1,-1,2}};
    const cells equal = {{2,-1,-1},{-1,1,-1},{-1,-1,2}};
    CHECK(!check(ctx, a, far, disjoint, -1).intersects);
    CHECK(check(ctx, a, corner, at_point, 0).touches);
    CHECK(check(ctx, a, side, along_edge, 1).touches);
    matrix m = check(ctx, a, cross, overlap, 2);
    CHECK(m.overlaps && !m.covers && !m.covered_by);
    m = check(ctx, a, inner, inside, 2);
    CHECK(m.covers && !m.covered_by && m.contains_in_interior && !m.overlaps);
    m = check(ctx, a, flush, touching_inside, 2);
    CHECK(m.covers && !m.contains_in_interior && !m.overlaps && !m.touches);
    m = check(ctx, a, a, equal, 2);
    CHECK(m.same_set && m.covers && m.covered_by && !m.contains_in_interior && !m.overlaps);
    handle copy;
    OK(cosmos_v1_mixed_region_chain(ctx, a, NULL, 0, &copy));
    CHECK(check(ctx, a, copy, equal, 2).same_set);
    CHECK(check(ctx, copy, side, along_edge, 1).touches);
    const handle all[] = {a,corner,side,far,cross,flush,inner,copy};
    for (uint32_t i = 0; i < ARRAY_SIZE(all); ++i) OK(cosmos_v1_release(ctx, all[i]));
}

static void holes_and_empty(cosmos_context *ctx) {
    const handle window = rect(ctx, -8, -8, 8, 8);
    const handle island = rect(ctx, -1, -1, 1, 1);
    const cosmos_round_support circle = {{3,3},{0,0},{0,0},COSMOS_ROUND_CIRCLE,2};
    const cosmos_round_support pad = {{5,0},{0,0},{0,0},COSMOS_ROUND_POINT,4};
    handle ring, cut, empty, none, disk;
    OK(cosmos_v1_round_union(ctx, &circle, 1, &ring));
    OK(cosmos_v1_round_union(ctx, &pad, 1, &disk));
    OK(cosmos_v1_difference(ctx, window, ring, &cut));
    OK(cosmos_v1_disk_union(ctx, NULL, 0, &empty));
    OK(cosmos_v1_round_union(ctx, NULL, 0, &none));
    const cells inside = {{2,1,2},{-1,-1,1},{-1,-1,2}};
    const cells disjoint = {{-1,-1,2},{-1,-1,1},{2,1,2}};
    const cells wall = {{-1,-1,2},{-1,1,-1},{2,1,2}};
    const cells both_empty = {{-1,-1,-1},{-1,-1,-1},{-1,-1,2}};
    const cells one_empty = {{-1,-1,2},{-1,-1,1},{-1,-1,2}};
    const cells tangent = {{-1,-1,2},{-1,0,1},{2,1,2}};
    const cells equal = {{2,-1,-1},{-1,1,-1},{-1,-1,2}};
    CHECK(check(ctx, window, ring, inside, 2).contains_in_interior);
    CHECK(!check(ctx, ring, island, disjoint, -1).intersects);
    CHECK(check(ctx, ring, cut, wall, 1).touches);
    CHECK(check(ctx, ring, ring, equal, 2).same_set);
    const handle arc = disk3(ctx);
    CHECK(check(ctx, arc, disk, tangent, 0).touches);
    matrix m = check(ctx, none, empty, both_empty, -1);
    CHECK(m.covers && m.covered_by && m.same_set && !m.contains_in_interior);
    m = check(ctx, ring, none, one_empty, -1);
    CHECK(m.covers && !m.covered_by && !m.contains_in_interior && !m.intersects);
    const handle all[] = {window,island,ring,cut,empty,none,disk,arc};
    for (uint32_t i = 0; i < ARRAY_SIZE(all); ++i) OK(cosmos_v1_release(ctx, all[i]));
}

static void failures_and_full(cosmos_context *ctx) {
    const handle source = rect(ctx, 0, 0, 10, 10), stale = rect(ctx, 2, 2, 5, 5);
    OK(cosmos_v1_release(ctx, stale));
    handle first, second, wire, point = 0;
    OK(cosmos_v1_offset(ctx, source, 2, &first));
    OK(cosmos_v1_offset(ctx, source, 3, &second));
    OK(cosmos_v1_boundary(ctx, source, &wire));
    cosmos_context *other;
    OK(cosmos_v1_open(&other));
    const handle foreign = rect(other, 0, 0, 3, 3);
    matrix output, before;
    memset(&before, 0x56, sizeof(before));
    output = before;
    const handle wrong[] = {foreign, stale, wire};
    cosmos_dimension d = 94;
    for (uint32_t i = 0; i < ARRAY_SIZE(wrong); ++i) {
        STATUS(cosmos_v1_relate_regions(ctx, first, wrong[i], &output), COSMOS_BAD_HANDLE);
        STATUS(cosmos_v1_intersection_dimension(ctx, wrong[i], second, &d), COSMOS_BAD_HANDLE);
        CHECK(!memcmp(&output, &before, sizeof(before)) && d == 94);
    }
    OK(cosmos_v1_close(other));
    STATUS(cosmos_v1_relate_regions(ctx, wire, wire, &output), COSMOS_BAD_HANDLE);
    OK(cosmos_v1_intersection_dimension(ctx, wire, wire, &d));
    CHECK(d == COSMOS_DIM_CURVE);
    cosmos_cancel *stop;
    OK(cosmos_v1_cancel_open(&stop));
    OK(cosmos_v1_set_cancel(ctx, stop));
    OK(cosmos_v1_cancel_request(stop));
    STATUS(cosmos_v1_relate_regions(ctx, second, first, &output), COSMOS_CANCELLED);
    STATUS(cosmos_v1_intersection_dimension(ctx, first, second, &d), COSMOS_CANCELLED);
    CHECK(!memcmp(&output, &before, sizeof(before)) && d == COSMOS_DIM_CURVE);
    OK(cosmos_v1_set_cancel(ctx, NULL));
    OK(cosmos_v1_cancel_close(stop));
    for (uint32_t i = 4; i < COSMOS_MAX_OBJECTS; ++i)
        OK(cosmos_v1_point(ctx, (cosmos_point){0,0}, &point));
    STATUS(cosmos_v1_point(ctx, (cosmos_point){0,0}, &point), COSMOS_LIMIT);
    OK(cosmos_v1_relate_regions(ctx, second, first, &output));
    CHECK(output.contains_in_interior && output.covers && !output.covered_by);
    OK(cosmos_v1_relate_regions(ctx, first, source, &output));
    CHECK(output.contains_in_interior && output.covers);
    OK(cosmos_v1_intersection_dimension(ctx, source, first, &d));
    CHECK(d == COSMOS_DIM_AREA);
    OK(cosmos_v1_release(ctx, source));
    OK(cosmos_v1_release(ctx, first));
    CHECK(output.cells[COSMOS_BOUNDARY][COSMOS_INTERIOR] == COSMOS_DIM_EMPTY);
    CHECK(output.cells[COSMOS_INTERIOR][COSMOS_BOUNDARY] == COSMOS_DIM_CURVE);
}

int main(void) {
    cosmos_context *ctx;
    OK(cosmos_v1_open(&ctx));
    rectangles(ctx);
    holes_and_empty(ctx);
    failures_and_full(ctx);
    OK(cosmos_v1_close(ctx));
    puts("两区域内边外九格、转置、闭交、包覆、相切、空集、同源外扩与满槽查询通过");
    return 0;
}
