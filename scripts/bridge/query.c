#include "query-test.h"

_Static_assert(sizeof(cosmos_relation) == 88, "cosmos_relation");
_Static_assert(sizeof(cosmos_nearest_row) == 56, "cosmos_nearest_row");
_Static_assert(sizeof(cosmos_nearest_arc) == 104, "cosmos_nearest_arc");

static void relations(cosmos_context *ctx, cosmos_handle square) {
    cosmos_handle corner = rect(ctx, 10, 10, 20, 20);
    cosmos_handle side = rect(ctx, 10, 0, 20, 10);
    cosmos_handle gap = rect(ctx, 11, 0, 20, 10);
    cosmos_dimension dim;
    OK(cosmos_v1_intersection_dimension(ctx, square, corner, &dim));
    CHECK(dim == COSMOS_DIM_POINT);
    OK(cosmos_v1_intersection_dimension(ctx, square, side, &dim));
    CHECK(dim == COSMOS_DIM_CURVE);
    OK(cosmos_v1_intersection_dimension(ctx, square, gap, &dim));
    CHECK(dim == COSMOS_DIM_EMPTY);
    OK(cosmos_v1_intersection_dimension(ctx, square, square, &dim));
    CHECK(dim == COSMOS_DIM_AREA);
    cosmos_handle a, b;
    OK(cosmos_v1_boundary(ctx, square, &a));
    OK(cosmos_v1_boundary(ctx, corner, &b));
    OK(cosmos_v1_release(ctx, corner));
    OK(cosmos_v1_intersection_dimension(ctx, a, b, &dim));
    CHECK(dim == COSMOS_DIM_POINT);
    OK(cosmos_v1_intersection_dimension(ctx, a, a, &dim));
    CHECK(dim == COSMOS_DIM_CURVE);
    STATUS(cosmos_v1_intersection_dimension(ctx, a, square, &dim), COSMOS_BAD_HANDLE);
    CHECK(dim == COSMOS_DIM_CURVE);
    const cosmos_fragment fold[] = {
        {{0, 0}, {4, 0}, {0, 0}, COSMOS_SEGMENT}, {{4, 0}, {2, 0}, {0, 0}, COSMOS_SEGMENT}
    };
    const cosmos_exact_contour folded[] = {{0, 2, COSMOS_CONTOUR_OPEN}};
    cosmos_relation report;
    OK(cosmos_v1_contour_relation(ctx, fold, 2, folded, 1, COSMOS_SELF_RELATION, &report));
    CHECK(report.kind == COSMOS_OVERLAP);
    CHECK(report.passages[0].kind == COSMOS_OVERLAP_SOURCE && report.passages[1].kind == COSMOS_OVERLAP_SOURCE);
    CHECK(report.passages[0].fragments[0].fragment + report.passages[1].fragments[0].fragment == 1);
    const cosmos_fragment joined[] = {
        {{-4, 0}, {0, 0}, {0, 0}, COSMOS_SEGMENT}, {{0, 0}, {4, 0}, {0, 0}, COSMOS_SEGMENT},
        {{0, 0}, {0, 4}, {0, 0}, COSMOS_SEGMENT}
    };
    const cosmos_exact_contour joins[] = {{0, 2, COSMOS_CONTOUR_OPEN}, {2, 1, COSMOS_CONTOUR_OPEN}};
    OK(cosmos_v1_contour_relation(ctx, joined, 3, joins, 2, COSMOS_SELF_RELATION, &report));
    CHECK(report.kind == COSMOS_NO_RELATION);
    OK(cosmos_v1_contour_relation(ctx, joined, 3, joins, 2, COSMOS_CROSS_RELATION, &report));
    CHECK(report.kind == COSMOS_CONTACT);
    const cosmos_passage joint = report.passages[report.passages[0].kind == COSMOS_ORDERED_JOIN ? 0 : 1];
    const cosmos_passage endpoint = report.passages[report.passages[0].kind == COSMOS_OPEN_START ? 0 : 1];
    CHECK(joint.kind == COSMOS_ORDERED_JOIN && endpoint.kind == COSMOS_OPEN_START);
    CHECK(joint.fragments[0].contour == 0 && joint.fragments[0].fragment == 0 && joint.fragments[1].fragment == 1);
    CHECK(endpoint.fragments[0].contour == 1 && endpoint.fragments[0].fragment == 0);
}

static void locations(cosmos_context *ctx, cosmos_handle square) {
    const cosmos_point queries[] = {{5, 5}, {10, 5}, {11, 5}, {5, 5}};
    cosmos_location where[4];
    OK(cosmos_v1_locate_batch(ctx, square, queries, 4, where));
    CHECK(where[0] == COSMOS_INTERIOR && where[1] == COSMOS_BOUNDARY && where[2] == COSMOS_EXTERIOR);
    CHECK(where[3] == where[0]);
    cosmos_handle larger;
    OK(cosmos_v1_offset(ctx, square, 1, &larger));
    OK(cosmos_v1_locate(ctx, larger, queries[2], &where[0]));
    CHECK(where[0] == COSMOS_BOUNDARY);
    const cosmos_point vertices[] = {
        {0, 0}, {10, 0}, {10, 10}, {0, 10}, {0, 0}, {10, 0}, {10, 10}, {0, 10}
    };
    const cosmos_contour contours[] = {{0, 8}};
    OK(cosmos_v1_locate_contours(ctx, vertices, 8, contours, 1, COSMOS_FILL_EVEN_ODD, queries, 4, where));
    CHECK(where[0] == COSMOS_EXTERIOR && where[3] == COSMOS_EXTERIOR);
    OK(cosmos_v1_locate_contours(ctx, vertices, 8, contours, 1, COSMOS_FILL_NON_ZERO, queries, 4, where));
    CHECK(where[0] == COSMOS_INTERIOR && where[1] == COSMOS_BOUNDARY && where[3] == COSMOS_INTERIOR);
}

static void nearest(cosmos_context *ctx, cosmos_handle square) {
    const cosmos_point queries[] = {{5, 5}, {0, 0}, {5, 5}};
    cosmos_handle report;
    cosmos_nearest_row row;
    OK(cosmos_v1_nearest(ctx, square, queries, 3, COSMOS_NEAREST_MATERIAL, &report));
    OK(cosmos_v1_nearest_row(ctx, report, 0, &row));
    CHECK(row.has_material && row.points == 1 && row.arcs == 0);
    CHECK(rational_integer(ctx, row.squared_distance) == 0);
    OK(cosmos_v1_release(ctx, report));
    OK(cosmos_v1_nearest(ctx, square, queries, 3, COSMOS_NEAREST_BOUNDARY, &report));
    OK(cosmos_v1_nearest_row(ctx, report, 2, &row));
    CHECK(row.query.x == 5 && row.query.y == 5 && row.points == 4 && row.arcs == 0);
    CHECK(rational_integer(ctx, row.squared_distance) == 25);
    uint32_t mask = 0;
    for (uint32_t i = 0; i < 4; ++i) {
        cosmos_scalar p[2];
        OK(cosmos_v1_nearest_point(ctx, report, 2, i, p));
        const int x = rational_integer(ctx, p[0]);
        const int y = rational_integer(ctx, p[1]);
        if (x == 0 && y == 5) mask |= 1;
        if (x == 10 && y == 5) mask |= 2;
        if (x == 5 && y == 0) mask |= 4;
        if (x == 5 && y == 10) mask |= 8;
    }
    CHECK(mask == 15);
    const cosmos_fragment fragments[] = {
        {{6, 0}, {0, 6}, {0, 0}, COSMOS_ARC_CCW}, {{0, 6}, {0, 5}, {0, 0}, COSMOS_SEGMENT},
        {{0, 5}, {5, 0}, {0, 0}, COSMOS_ARC_CW}, {{5, 0}, {6, 0}, {0, 0}, COSMOS_SEGMENT},
        {{-6, 0}, {0, -6}, {0, 0}, COSMOS_ARC_CCW}, {{0, -6}, {0, -5}, {0, 0}, COSMOS_SEGMENT},
        {{0, -5}, {-5, 0}, {0, 0}, COSMOS_ARC_CW}, {{-5, 0}, {-6, 0}, {0, 0}, COSMOS_SEGMENT},
        {{-4, 4}, {-3, 4}, {0, 0}, COSMOS_SEGMENT}, {{-3, 4}, {-3, 5}, {0, 0}, COSMOS_SEGMENT},
        {{-3, 5}, {-4, 5}, {0, 0}, COSMOS_SEGMENT}, {{-4, 5}, {-4, 4}, {0, 0}, COSMOS_SEGMENT}
    };
    const cosmos_contour contours[] = {{0, 4}, {4, 4}, {8, 4}};
    cosmos_handle source;
    OK(cosmos_v1_region(ctx, fragments, ARRAY_SIZE(fragments), contours, ARRAY_SIZE(contours), &source));
    OK(cosmos_v1_nearest(ctx, source, &queries[1], 1, COSMOS_NEAREST_MATERIAL, &report));
    OK(cosmos_v1_release(ctx, source));
    OK(cosmos_v1_nearest_row(ctx, report, 0, &row));
    CHECK(row.points == 1 && row.arcs == 2 && rational_integer(ctx, row.squared_distance) == 25);
    cosmos_scalar p[2];
    OK(cosmos_v1_nearest_point(ctx, report, 0, 0, p));
    CHECK(rational_integer(ctx, p[0]) == -3 && rational_integer(ctx, p[1]) == 4);
    const cosmos_scalar keep = p[0];
    STATUS(cosmos_v1_nearest_point(ctx, report, 0, 1, p), COSMOS_RANGE);
    CHECK(p[0].owner == keep.owner && p[0].row == keep.row && p[0].field == keep.field);
    uint32_t arcs = 0;
    for (uint32_t i = 0; i < 2; ++i) {
        cosmos_nearest_arc arc;
        OK(cosmos_v1_nearest_arc(ctx, report, 0, i, &arc));
        const int x = rational_integer(ctx, arc.endpoints[0]);
        CHECK(!arc.full_circle && (x == 5 || x == -5));
        arcs |= x == 5 ? 1u : 2u;
        CHECK(rational_integer(ctx, arc.endpoints[1]) == 0);
        CHECK(rational_integer(ctx, arc.endpoints[2]) == 0);
        CHECK(rational_integer(ctx, arc.endpoints[3]) == x);
    }
    CHECK(arcs == 3);
    cosmos_nearest_arc beyond = {0};
    beyond.full_circle = 77;
    STATUS(cosmos_v1_nearest_arc(ctx, report, 0, 2, &beyond), COSMOS_RANGE);
    CHECK(beyond.full_circle == 77);
    STATUS(cosmos_v1_nearest_arc(ctx, report, 1, 0, &beyond), COSMOS_RANGE);
    CHECK(beyond.full_circle == 77);
    OK(cosmos_v1_release(ctx, report));
    cosmos_scalar_info info;
    STATUS(cosmos_v1_scalar_info(ctx, p[0], &info), COSMOS_BAD_HANDLE);

    const cosmos_handle disk = disk3(ctx);
    OK(cosmos_v1_nearest(ctx, disk, &queries[1], 1, COSMOS_NEAREST_BOUNDARY, &report));
    OK(cosmos_v1_nearest_row(ctx, report, 0, &row));
    CHECK(row.points == 0 && row.arcs == 1 && rational_integer(ctx, row.squared_distance) == 9);
    cosmos_nearest_arc full;
    OK(cosmos_v1_nearest_arc(ctx, report, 0, 0, &full));
    CHECK(full.full_circle && full.endpoints[0].owner == 0);
    OK(cosmos_v1_region(ctx, NULL, 0, NULL, 0, &source));
    OK(cosmos_v1_nearest(ctx, source, &queries[1], 1, COSMOS_NEAREST_MATERIAL, &report));
    OK(cosmos_v1_nearest_row(ctx, report, 0, &row));
    CHECK(!row.has_material && row.points == 0 && row.arcs == 0 && row.squared_distance.owner == 0);
}

int main(void) {
    cosmos_context *ctx;
    OK(cosmos_v1_open(&ctx));
    const cosmos_handle square = rect(ctx, 0, 0, 10, 10);
    relations(ctx, square);
    locations(ctx, square);
    nearest(ctx, square);
    OK(cosmos_v1_close(ctx));
    puts("关系、原序定位、全部精确最近见证通过");
    return 0;
}
