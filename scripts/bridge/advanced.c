#include "cosmos.h"
#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>

_Static_assert(sizeof(cosmos_topology_row) == 104, "cosmos_topology_row");
_Static_assert(sizeof(cosmos_polygon) == 24 && offsetof(cosmos_polygon, point_count) == 16, "cosmos_polygon");
_Static_assert(sizeof(cosmos_disk) == 12 && sizeof(cosmos_round_segment) == 20, "industrial input");

#define CHECK(condition) do { \
    if (!(condition)) { fprintf(stderr, "advanced.c:%d: %s\n", __LINE__, #condition); exit(1); } \
} while (0)
#define STATUS(call, expected) do { \
    const cosmos_status actual = (call); \
    if (actual != (expected)) { fprintf(stderr, "advanced.c:%d: %s returned %u, expected %u\n", \
        __LINE__, #call, actual, (unsigned)(expected)); exit(1); } \
} while (0)
#define OK(call) STATUS(call, COSMOS_OK)

static cosmos_handle point(cosmos_context *ctx, int x, int y) {
    cosmos_handle out;
    OK(cosmos_v1_point(ctx, (cosmos_point){x, y}, &out));
    return out;
}

static void network(cosmos_context *ctx) {
    const cosmos_fragment edges[9] = {
        {{0,0},{10,0},{0,0},COSMOS_SEGMENT}, {{10,0},{10,10},{0,0},COSMOS_SEGMENT},
        {{10,10},{0,10},{0,0},COSMOS_SEGMENT}, {{0,10},{0,0},{0,0},COSMOS_SEGMENT},
        {{3,3},{7,3},{0,0},COSMOS_SEGMENT}, {{7,3},{7,7},{0,0},COSMOS_SEGMENT},
        {{7,7},{3,7},{0,0},COSMOS_SEGMENT}, {{3,7},{3,3},{0,0},COSMOS_SEGMENT},
        {{0,5},{3,5},{0,0},COSMOS_SEGMENT}
    };
    const cosmos_exact_contour contours[] = {
        {0,4,COSMOS_CONTOUR_CLOSED}, {4,4,COSMOS_CONTOUR_CLOSED}, {8,1,COSMOS_CONTOUR_OPEN}
    };
    cosmos_handle support, net;
    OK(cosmos_v1_wire(ctx, edges, 9, contours, 3, &support));
    OK(cosmos_v1_network(ctx, support, &net));
    OK(cosmos_v1_release(ctx, support));
    cosmos_network_info info;
    cosmos_topology_row row, twin, next;
    OK(cosmos_v1_network_info(ctx, net, &info));
    CHECK(info.counts[3] == 3 && info.counts[4] == 9 && info.counts[5] == 3);
    uint32_t bridge_found = 0;
    for (uint64_t half = 0; half < info.counts[2]; ++half) {
        OK(cosmos_v1_network_rows(ctx, net, COSMOS_NETWORK_HALVES, 0, half, 1, &row));
        OK(cosmos_v1_network_rows(ctx, net, COSMOS_NETWORK_HALVES, 0, row.values[3], 1, &twin));
        OK(cosmos_v1_network_rows(ctx, net, COSMOS_NETWORK_HALVES, 0, row.values[4], 1, &next));
        CHECK(twin.values[3] == half && twin.values[5] == row.values[6]);
        CHECK(next.values[1] == row.values[2] && next.values[5] == row.values[5]);
        if (row.values[5] != 0 && row.values[5] == row.values[6]) {
            ++bridge_found;
            OK(cosmos_v1_network_rows(ctx, net, COSMOS_NETWORK_OUTGOING, row.values[1], 0, 1, &next));
            CHECK(next.values[0] < info.counts[2]);
        }
    }
    CHECK(bridge_found == 2);
    cosmos_exact_edge exact;
    cosmos_scalar p[2];
    OK(cosmos_v1_exact_edge(ctx, net, 0, &exact));
    OK(cosmos_v1_exact_point(ctx, net, exact.points[0], p));
    cosmos_scalar_info scalar;
    OK(cosmos_v1_scalar_info(ctx, p[0], &scalar));
    CHECK(scalar.form == COSMOS_SCALAR_RATIONAL);
    cosmos_wire_subinterval sub;
    OK(cosmos_v1_wire_subinterval(ctx, net, 0, 0, &sub));
    CHECK(sub.claims > 0);
    OK(cosmos_v1_scalar_info(ctx, sub.coordinates[0], &scalar));
    OK(cosmos_v1_network_rows(ctx, net, COSMOS_NETWORK_CLAIMS, 0, 0, 1, &row));
    CHECK(row.values[0] < info.counts[4]);
    OK(cosmos_v1_network_rows(ctx, net, COSMOS_NETWORK_SOURCES, 0, 8, 1, &row));
    CHECK(row.values[0] == 2 && row.values[1] == 0 && row.values[2] == 0);

    cosmos_handle invalid = 99;
    STATUS(cosmos_v1_face(ctx, net, 0, &invalid), COSMOS_BAD_ARGUMENT);
    STATUS(cosmos_v1_face(ctx, net, 3, &invalid), COSMOS_RANGE);
    CHECK(invalid == 99);
    cosmos_handle pieces, merged, rings[2];
    OK(cosmos_v1_polygonize(ctx, net, &pieces));
    OK(cosmos_v1_merge_faces(ctx, net, &merged));
    OK(cosmos_v1_face(ctx, net, 1, &rings[0]));
    OK(cosmos_v1_face(ctx, net, 2, &rings[1]));
    OK(cosmos_v1_release(ctx, net));
    STATUS(cosmos_v1_scalar_info(ctx, sub.coordinates[0], &scalar), COSMOS_BAD_HANDLE);
    cosmos_shape shape;
    OK(cosmos_v1_shape(ctx, merged, &shape));
    CHECK(shape.walks == 1 && shape.components == 2);
    uint64_t count;
    OK(cosmos_v1_part_count(ctx, pieces, &count));
    CHECK(count == 2);
    for (uint64_t i = 0; i < count; ++i) {
        cosmos_part_info part;
        OK(cosmos_v1_part_info(ctx, pieces, i, &part));
        CHECK(part.face == i + 1);
        OK(cosmos_v1_shape(ctx, rings[i], &shape));
        CHECK(shape.walks == part.walks && shape.components == part.components);
    }
    cosmos_handle extracted;
    OK(cosmos_v1_part(ctx, pieces, 0, &extracted));
    OK(cosmos_v1_release(ctx, pieces));
    OK(cosmos_v1_shape(ctx, extracted, &shape));
    CHECK(shape.dimension == 2);

    const cosmos_fragment cut = {{0,5},{10,5},{0,0},COSMOS_SEGMENT};
    OK(cosmos_v1_wire(ctx, &cut, 1, &(cosmos_exact_contour){0,1,COSMOS_CONTOUR_OPEN}, 1, &support));
    OK(cosmos_v1_split(ctx, merged, support, &pieces));
    OK(cosmos_v1_release(ctx, merged));
    OK(cosmos_v1_release(ctx, support));
    OK(cosmos_v1_part_count(ctx, pieces, &count));
    CHECK(count == 2);
    OK(cosmos_v1_part(ctx, pieces, 0, &extracted));
    OK(cosmos_v1_release(ctx, pieces));
    OK(cosmos_v1_exact_edge(ctx, extracted, 0, &exact));
    CHECK(exact.kind == COSMOS_SEGMENT);
    puts("嵌套线网、同面桥、无界面、原始来源及分割自持通过");
}

static void industrial(cosmos_context *ctx) {
    const cosmos_disk disks[] = {{{0,0},0},{{0,0},3},{{3,0},3},{{0,0},1}};
    cosmos_handle hits, area, distance;
    OK(cosmos_v1_disk_contacts(ctx, disks, 4, &hits));
    OK(cosmos_v1_disk_union(ctx, disks, 4, &area));
    cosmos_contact_info info;
    cosmos_contact_row rows[4];
    OK(cosmos_v1_contact_info(ctx, hits, &info));
    CHECK(info.kind == COSMOS_CONTACT_DISKS && info.rows == 2);
    OK(cosmos_v1_contact_rows(ctx, hits, 0, 2, rows));
    uint32_t flags = 0;
    for (size_t i = 0; i < 2; ++i) {
        CHECK(rows[i].indices[0] == 1);
        if (rows[i].indices[1] == 2) {
            CHECK(rows[i].relation == COSMOS_DISK_EXTERNAL_TANGENT && rows[i].dimension == 0);
            flags |= 1;
        } else {
            CHECK(rows[i].indices[1] == 3 && rows[i].relation == COSMOS_DISK_FIRST_CONTAINS);
            flags |= 2;
        }
    }
    CHECK(flags == 3);
    OK(cosmos_v1_distance(ctx, area, point(ctx, 5, 0), &distance));
    int32_t order = 99;
    OK(cosmos_v1_compare_distance(ctx, distance, 1, &order));
    CHECK(order < 0);
    OK(cosmos_v1_compare_distance(ctx, distance, 0, &order));
    CHECK(order > 0);

    const cosmos_round_segment strokes[] = {{{{0,0},{0,0}},0}, {{{0,0},{0,0}},3}, {{{3,0},{3,0}},3}};
    OK(cosmos_v1_compare_round(ctx, strokes[0], strokes[1], 0, &order));
    CHECK(order == COSMOS_ROUND_EMPTY);
    OK(cosmos_v1_compare_round(ctx, strokes[1], strokes[2], 0, &order));
    CHECK(order == COSMOS_ROUND_EQUAL);
    OK(cosmos_v1_round_clearances(ctx, strokes, 3, strokes + 1, 2, 0, &hits));
    OK(cosmos_v1_contact_info(ctx, hits, &info));
    CHECK(info.kind == COSMOS_CONTACT_ROUND && info.rows == 4);
    OK(cosmos_v1_contact_rows(ctx, hits, 0, 4, rows));
    flags = 0;
    for (size_t i = 0; i < 4; ++i) {
        CHECK(rows[i].indices[0] >= 1 && rows[i].indices[0] <= 2 && rows[i].indices[1] < 2);
        CHECK(rows[i].relation == COSMOS_ROUND_EQUAL && rows[i].dimension == -1);
        flags |= 1u << (2 * (rows[i].indices[0] - 1) + rows[i].indices[1]);
    }
    CHECK(flags == 15);
    rows[0].relation = 77;
    STATUS(cosmos_v1_contact_rows(ctx, hits, 4, 1, rows), COSMOS_RANGE);
    CHECK(rows[0].relation == 77);
    puts("奇数直径相切、零径空、零长盘、重叠输入与左右原索引通过");
}

static void meshes(cosmos_context *ctx) {
    const cosmos_point hull[] = {{0,0},{0,10},{10,10},{10,0},{3,3},{7,3},{7,7},{3,7}};
    const cosmos_contour rings[] = {{0,4},{4,4}};
    const cosmos_polygon polygon = {hull,rings,8,2};
    cosmos_handle mesh;
    OK(cosmos_v1_constrained_delaunay(ctx, polygon, &mesh));
    cosmos_mesh_info info;
    OK(cosmos_v1_mesh_info(ctx, mesh, &info));
    CHECK(info.dimension == 2 && info.vertices == 8 && info.triangles == 10 && info.material_triangles == 8);
    uint32_t boundary = 0, hole = 0;
    for (uint64_t i = 0; i < info.edges; ++i) {
        cosmos_topology_row edge, a, b;
        OK(cosmos_v1_mesh_rows(ctx, mesh, COSMOS_MESH_EDGES, i, 1, &edge));
        if (edge.values[4] == COSMOS_ABSENT) continue;
        CHECK(edge.values[4] < 2 && edge.values[5] < 4 && edge.values[7] < 2);
        const uint64_t base = rings[edge.values[4]].first;
        const cosmos_point start = hull[base + edge.values[5]];
        const cosmos_point end = hull[base + ((edge.values[5] + 1) % 4)];
        OK(cosmos_v1_mesh_rows(ctx, mesh, COSMOS_MESH_VERTICES, edge.values[edge.values[7]], 1, &a));
        OK(cosmos_v1_mesh_rows(ctx, mesh, COSMOS_MESH_VERTICES, edge.values[1 - edge.values[7]], 1, &b));
        CHECK((int64_t)a.values[0] == start.x && (int64_t)a.values[1] == start.y);
        CHECK((int64_t)b.values[0] == end.x && (int64_t)b.values[1] == end.y);
        ++boundary;
        if (edge.values[4] == 1) ++hole;
    }
    CHECK(boundary == 8 && hole == 4);
    for (uint64_t i = 0; i < info.triangles; ++i) {
        cosmos_topology_row triangle, other;
        OK(cosmos_v1_mesh_rows(ctx, mesh, COSMOS_MESH_TRIANGLES, i, 1, &triangle));
        for (size_t side = 0; side < 3; ++side) {
            if (triangle.values[6 + side] == COSMOS_ABSENT) continue;
            OK(cosmos_v1_mesh_rows(ctx, mesh, COSMOS_MESH_TRIANGLES, triangle.values[6 + side], 1, &other));
            const uint64_t neighbor_side = triangle.values[9 + side];
            CHECK(neighbor_side < 3 && other.values[6 + neighbor_side] == i);
            CHECK(other.values[3 + neighbor_side] == triangle.values[3 + side]);
        }
    }
    OK(cosmos_v1_release(ctx, mesh));
    const cosmos_point sites[] = {{0,0},{1,0},{2,0},{0,1}};
    const uint32_t counts[] = {0,1,3,4};
    for (int i = 0; i < 4; ++i) {
        cosmos_handle point_set;
        OK(cosmos_v1_point_set(ctx, sites, counts[i], &point_set));
        OK(cosmos_v1_delaunay(ctx, point_set, &mesh));
        OK(cosmos_v1_release(ctx, point_set));
        OK(cosmos_v1_mesh_info(ctx, mesh, &info));
        CHECK(info.dimension == i - 1 && info.vertices == counts[i]);
        OK(cosmos_v1_release(ctx, mesh));
    }
    puts("带孔 CDT 的原约束、双向邻接和 DT 四种状态通过");
}

static void sums_and_convex(cosmos_context *ctx) {
    const cosmos_point large[] = {{999999990,0},{999999999,0},{999999999,2},{999999990,2}};
    const cosmos_contour contour = {0,4};
    const cosmos_polygon polygon = {large,&contour,4,1};
    const cosmos_polygon empty = {NULL,NULL,0,0};
    cosmos_handle sum, grid;
    OK(cosmos_v1_minkowski(ctx, polygon, polygon, &sum));
    OK(cosmos_v1_export_grid(ctx, sum, (cosmos_grid){0,0,1,0}, &grid));
    cosmos_grid_point p;
    OK(cosmos_v1_grid_points(ctx, grid, 0, 1, &p));
    CHECK(p.x == INT64_C(1999999980));
    cosmos_handle unchanged = 99;
    const cosmos_point invalid[] = {{0,0},{1000000001,0},{1,1},{0,1}};
    STATUS(cosmos_v1_minkowski(ctx, empty, (cosmos_polygon){invalid,&contour,4,1}, &unchanged),
        COSMOS_COORDINATE_OUT_OF_RANGE);
    const cosmos_point crossed[] = {{0,0},{4,4},{0,4},{4,0}};
    STATUS(cosmos_v1_minkowski(ctx, (cosmos_polygon){crossed,&contour,4,1}, empty, &unchanged),
        COSMOS_BAD_ARGUMENT);
    CHECK(unchanged == 99);
    OK(cosmos_v1_minkowski(ctx, polygon, empty, &sum));
    cosmos_shape shape;
    OK(cosmos_v1_shape(ctx, sum, &shape));
    CHECK(shape.dimension == -1);

    const cosmos_point square[] = {{0,0},{2,0},{2,2},{0,2}};
    const cosmos_point rectangle[] = {{0,0},{6,0},{6,2},{0,2}};
    cosmos_handle inset, segment, regular, erased, offset, distance;
    OK(cosmos_v1_convex_inset(ctx, square, 4, 1, COSMOS_CONVEX_ORDINARY, &inset));
    OK(cosmos_v1_convex_inset(ctx, rectangle, 4, 1, COSMOS_CONVEX_ORDINARY, &segment));
    OK(cosmos_v1_convex_inset(ctx, rectangle, 4, 1, COSMOS_CONVEX_REGULAR, &regular));
    OK(cosmos_v1_convex_inset(ctx, square, 4, 2, COSMOS_CONVEX_ORDINARY, &erased));
    OK(cosmos_v1_convex_offset(ctx, square, 4, 1, &offset));
    OK(cosmos_v1_shape(ctx, inset, &shape));
    CHECK(shape.kind == COSMOS_KIND_ALGEBRAIC_POINT && shape.dimension == 0);
    OK(cosmos_v1_shape(ctx, segment, &shape));
    CHECK(shape.kind == COSMOS_KIND_ALGEBRAIC_SEGMENT && shape.points == 2 && shape.edges == 1);
    OK(cosmos_v1_shape(ctx, regular, &shape));
    CHECK(shape.dimension == -1);
    OK(cosmos_v1_shape(ctx, erased, &shape));
    CHECK(shape.dimension == -1 && erased != 0);
    OK(cosmos_v1_shape(ctx, offset, &shape));
    CHECK(shape.kind == COSMOS_KIND_ALGEBRAIC_REGION && shape.dimension == 2);
    cosmos_exact_edge edge;
    OK(cosmos_v1_exact_edge(ctx, segment, 0, &edge));
    CHECK(edge.kind == COSMOS_SEGMENT && edge.carrier[0].owner == 0);
    cosmos_scalar_info scalar;
    OK(cosmos_v1_scalar_info(ctx, edge.coordinates[0], &scalar));
    CHECK(scalar.form == COSMOS_SCALAR_COMPACT_SUM || scalar.form == COSMOS_SCALAR_COMPACT_QUOTIENT);
    OK(cosmos_v1_export_grid(ctx, segment, (cosmos_grid){0,0,1,0}, &grid));
    OK(cosmos_v1_grid_points(ctx, grid, 0, 1, &p));
    CHECK(p.y == 1 && (p.x == 1 || p.x == 5));
    int32_t order;
    uint32_t zero_endpoints = 0;
    for (uint64_t index = 0; index < 2; ++index) {
        OK(cosmos_v1_distance_at(ctx, segment, index, inset, COSMOS_ABSENT, &distance));
        OK(cosmos_v1_compare_distance(ctx, distance, 0, &order));
        CHECK(order >= 0);
        if (order == 0) ++zero_endpoints;
        else {
            OK(cosmos_v1_compare_distance(ctx, distance, 4, &order));
            CHECK(order == 0);
        }
        OK(cosmos_v1_release(ctx, distance));
    }
    CHECK(zero_endpoints == 1);
    OK(cosmos_v1_distance(ctx, segment, point(ctx, 3, 1), &distance));
    OK(cosmos_v1_compare_distance(ctx, distance, 0, &order));
    CHECK(order == 0);
    puts("集合和扩展域、空侧仍验输入、凸内缩精确降维及网格通过");
}

int main(void) {
    cosmos_context *ctx;
    OK(cosmos_v1_open(&ctx));
    network(ctx);
    industrial(ctx);
    meshes(ctx);
    sums_and_convex(ctx);
    OK(cosmos_v1_close(ctx));
    return 0;
}
