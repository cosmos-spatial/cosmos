#include "round-trace-test.h"
#include <stddef.h>

_Static_assert(sizeof(cosmos_round_contact) == 192, "contact size");
_Static_assert(offsetof(cosmos_round_contact, left_count) == 168, "left count");
_Static_assert(offsetof(cosmos_round_contact, kind) == 184, "kind offset");

typedef cosmos_round_support support;

static cosmos_handle trace(cosmos_context *ctx, const support *left, uint32_t n,
                           const support *right, uint32_t m, int dim, uint64_t curves, uint64_t points) {
    cosmos_handle h;
    cosmos_shape s;
    OK(cosmos_v1_trace_round_intersection(ctx, left, n, right, m, &h));
    OK(cosmos_v1_shape(ctx, h, &s));
    CHECK(s.kind == COSMOS_KIND_ROUND_INTERSECTION_TRACE && s.dimension == dim);
    CHECK(s.edges == curves && s.points == points && (s.walks > 0) == (dim == COSMOS_DIM_AREA));
    return h;
}

static void origins(cosmos_context *ctx, cosmos_handle h, int dim, uint32_t side,
                    uint32_t count, const uint32_t *want) {
    uint32_t ids[4] = {97,97,97,97};
    CHECK(count > 0 && count <= ARRAY_SIZE(ids));
    OK(cosmos_v1_round_contact_sources(ctx, h, dim, 0, side, 0, count, ids));
    CHECK(!memcmp(ids, want, count * sizeof(*ids)));
    OK(cosmos_v1_round_contact_sources(ctx, h, dim, 0, side, count, 0, NULL));
    OK(cosmos_v1_round_contact_sources(ctx, h, dim, 0, side, count-1, 1, ids));
    CHECK(ids[0] == want[count-1]);
}

static void release_parts(cosmos_context *ctx, cosmos_handle parts[3]) {
    for (int i = 0; i < 3; ++i) OK(cosmos_v1_release(ctx, parts[i]));
}

static void mixed(cosmos_context *ctx) {
    const support left[] = {
        {{0,0},{10,0},{0,0},COSMOS_SEGMENT,3},
        {{10,0},{0,0},{0,0},COSMOS_SEGMENT,3},
        {{0,0},{0,0},{0,0},COSMOS_ROUND_POINT,3},
        {{20,0},{0,0},{0,0},COSMOS_ROUND_POINT,3},
        {{19,0},{0,0},{0,0},COSMOS_ROUND_POINT,5},
        {{36,0},{0,0},{0,0},COSMOS_ROUND_POINT,6}
    };
    const support right[] = {
        {{0,0},{0,0},{0,0},COSMOS_ROUND_POINT,0},
        {{0,4},{10,4},{0,0},COSMOS_SEGMENT,5},
        {{23,0},{0,0},{0,0},COSMOS_ROUND_POINT,3},
        {{10,4},{0,4},{0,0},COSMOS_SEGMENT,5},
        {{0,4},{10,4},{0,0},COSMOS_SEGMENT,5},
        {{37,0},{0,0},{0,0},COSMOS_ROUND_POINT,6}
    };
    const cosmos_handle h = trace(ctx, left, 6, right, 6, 2, 1, 1);
    cosmos_round_contact line, dot;
    OK(cosmos_v1_round_contact(ctx, h, COSMOS_DIM_CURVE, 0, &line));
    OK(cosmos_v1_round_contact(ctx, h, COSMOS_DIM_POINT, 0, &dot));
    CHECK(line.kind == COSMOS_SEGMENT && !line.reserved && line.left_count == 2 && line.right_count == 3);
    CHECK(dot.kind == COSMOS_ROUND_POINT && !dot.reserved && dot.left_count == 2 && dot.right_count == 1);
    CHECK(!dot.coordinates[2].owner && !dot.coordinates[3].owner && !dot.carrier[0].owner);
    /* 左 2 号圆盘只碰共边端点。两个重复直段与右侧三个原号形成六种配对。 */
    const uint32_t lc[] = {0,1}, rc[] = {1,3,4}, lp[] = {3,4}, rp[] = {2};
    origins(ctx, h, 1, 0, 2, lc);
    origins(ctx, h, 1, 1, 3, rc);
    origins(ctx, h, 0, 0, 2, lp);
    origins(ctx, h, 0, 1, 1, rp);
    const cosmos_handle swapped = trace(ctx, right, 6, left, 6, 2, 1, 1);
    origins(ctx, swapped, 1, 1, 2, lc);
    origins(ctx, swapped, 1, 0, 3, rc);
    origins(ctx, swapped, 0, 1, 2, lp);
    origins(ctx, swapped, 0, 0, 1, rp);
    OK(cosmos_v1_release(ctx, swapped));

    cosmos_handle normal, pieces[3], out = 88;
    OK(cosmos_v1_round_intersection_all(ctx, left, 6, right, 6, &normal));
    OK(cosmos_v1_take_parts(ctx, normal, pieces));
    cosmos_exact_edge edge;
    cosmos_scalar point[2];
    OK(cosmos_v1_exact_edge(ctx, pieces[1], 0, &edge));
    OK(cosmos_v1_exact_point(ctx, pieces[2], 0, point));
    for (int i = 0; i < 4; ++i) same_knot(ctx, line.coordinates[i], edge.coordinates[i]);
    for (int i = 0; i < 3; ++i) same_knot(ctx, line.carrier[i], edge.carrier[i]);
    for (int i = 0; i < 2; ++i) same_knot(ctx, dot.coordinates[i], point[i]);
    release_parts(ctx, pieces);
    cosmos_scalar_info info;
    cosmos_scalar forged = dot.coordinates[0];
    forged.table = line.coordinates[0].table;
    STATUS(cosmos_v1_scalar_info(ctx, forged, &info), COSMOS_RANGE);
    forged = line.coordinates[0];
    forged.table = dot.coordinates[0].table;
    STATUS(cosmos_v1_scalar_info(ctx, forged, &info), COSMOS_RANGE);
    forged = dot.coordinates[0];
    forged.field = 2;
    STATUS(cosmos_v1_scalar_info(ctx, forged, &info), COSMOS_RANGE);
    forged = line.coordinates[0];
    forged.row = UINT64_MAX;
    STATUS(cosmos_v1_scalar_info(ctx, forged, &info), COSMOS_RANGE);
    cosmos_round_contact bad = {0};
    bad.kind = 68;
    STATUS(cosmos_v1_round_contact(ctx, h, 2, 0, &bad), COSMOS_BAD_ARGUMENT);
    STATUS(cosmos_v1_round_contact(ctx, h, 1, 1, &bad), COSMOS_RANGE);
    STATUS(cosmos_v1_round_contact(ctx, h, 0, UINT64_MAX, &bad), COSMOS_RANGE);
    CHECK(bad.kind == 68);
    uint32_t ids[2] = {12,13};
    STATUS(cosmos_v1_round_contact_sources(ctx, h, 0, 0, 2, 0, 1, ids), COSMOS_BAD_ARGUMENT);
    STATUS(cosmos_v1_round_contact_sources(ctx, h, 1, 0, 1, 2, 2, ids), COSMOS_RANGE);
    STATUS(cosmos_v1_round_contact_sources(ctx, h, 0, 0, 1, UINT64_MAX, 1, ids), COSMOS_RANGE);
    CHECK(ids[0] == 12 && ids[1] == 13);
    STATUS(cosmos_v1_take_round_region(ctx, h, &out), COSMOS_BAD_HANDLE);
    CHECK(out == 88);

    cosmos_cancel *stop;
    OK(cosmos_v1_cancel_open(&stop));
    OK(cosmos_v1_set_cancel(ctx, stop));
    OK(cosmos_v1_cancel_request(stop));
    STATUS(cosmos_v1_trace_round_intersection(ctx, NULL, 0, NULL, 0, &out), COSMOS_CANCELLED);
    CHECK(out == 88);
    OK(cosmos_v1_round_contact(ctx, h, 0, 0, &dot));
    origins(ctx, h, 0, 0, 2, lp);
    OK(cosmos_v1_take_round_intersection(ctx, h, &out));
    STATUS(cosmos_v1_scalar_info(ctx, dot.coordinates[0], &info), COSMOS_BAD_HANDLE);
    STATUS(cosmos_v1_round_contact(ctx, h, 0, 0, &bad), COSMOS_BAD_HANDLE);
    OK(cosmos_v1_set_cancel(ctx, NULL));
    OK(cosmos_v1_cancel_close(stop));
    cosmos_shape s;
    OK(cosmos_v1_shape(ctx, out, &s));
    CHECK(s.kind == COSMOS_KIND_ALGEBRAIC_INTERSECTION && s.dimension == 2);
    cosmos_handle q, d;
    OK(cosmos_v1_point(ctx, (cosmos_point){21,0}, &q));
    const cosmos_operand a = {out,0,0,COSMOS_OPERAND_SET,0}, b = {q,0,0,COSMOS_OPERAND_SET,0};
    OK(cosmos_v1_distance_between(ctx, a, b, &d));
    OK(cosmos_v1_take_parts(ctx, out, pieces));
    release_parts(ctx, pieces);
    OK(cosmos_v1_release(ctx, q));
    int32_t order;
    OK(cosmos_v1_compare_distance(ctx, d, 0, &order));
    CHECK(order > 0);
    OK(cosmos_v1_compare_distance(ctx, d, 1, &order));
    CHECK(order < 0);
    OK(cosmos_v1_release(ctx, d));
}

static void no_residue_and_full(cosmos_context *ctx) {
    const support disk = {{0,0},{0,0},{0,0},COSMOS_ROUND_POINT,6};
    const support invalid = {{0,0},{0,0},{0,0},COSMOS_SEGMENT,0};
    cosmos_handle out = 79, last = 0;
    STATUS(cosmos_v1_trace_round_intersection(ctx, NULL, 0, &invalid, 1, &out), COSMOS_BAD_ARGUMENT);
    CHECK(out == 79);
    const cosmos_handle none = trace(ctx, NULL, 0, &disk, 1, -1, 0, 0);
    OK(cosmos_v1_release(ctx, none));
    const cosmos_handle full = trace(ctx, &disk, 1, &disk, 1, 2, 0, 0);
    cosmos_round_contact row;
    STATUS(cosmos_v1_round_contact(ctx, full, 0, 0, &row), COSMOS_RANGE);
    STATUS(cosmos_v1_round_contact(ctx, full, 1, 0, &row), COSMOS_RANGE);
    OK(cosmos_v1_take_round_intersection(ctx, full, &out));
    STATUS(cosmos_v1_round_contact(ctx, out, 0, 0, &row), COSMOS_BAD_HANDLE);
    OK(cosmos_v1_release(ctx, out));

    const support ring = {{5,0},{0,0},{0,0},COSMOS_ROUND_CIRCLE,4};
    cosmos_handle h;
    OK(cosmos_v1_trace_round_intersection(ctx, &ring, 1, &disk, 1, &h));
    cosmos_shape s;
    OK(cosmos_v1_shape(ctx, h, &s));
    CHECK(s.dimension == 1 && s.edges && !s.points && !s.walks);
    for (uint64_t i = 0; i < s.edges; ++i) {
        OK(cosmos_v1_round_contact(ctx, h, 1, i, &row));
        CHECK(row.kind == COSMOS_ARC_CCW && row.left_count == 1 && row.right_count == 1);
        cosmos_scalar_info info;
        OK(cosmos_v1_scalar_info(ctx, row.carrier[2], &info));
        CHECK(info.form == COSMOS_SCALAR_GENERAL);
    }
    for (uint32_t i = 1; i < COSMOS_MAX_OBJECTS; ++i)
        OK(cosmos_v1_point(ctx, (cosmos_point){0,0}, &last));
    out = 79;
    STATUS(cosmos_v1_take_round_intersection(ctx, h, &out), COSMOS_LIMIT);
    CHECK(out == 79);
    OK(cosmos_v1_round_contact(ctx, h, 1, 0, &row));
    OK(cosmos_v1_release(ctx, last));
    OK(cosmos_v1_take_round_intersection(ctx, h, &out));
    OK(cosmos_v1_release(ctx, out));
}

int main(void) {
    cosmos_context *ctx;
    OK(cosmos_v1_open(&ctx));
    mixed(ctx);
    no_residue_and_full(ctx);
    OK(cosmos_v1_close(ctx));
    puts("双批接触的曲段、孤点、全部来源、整集移交和释放通过");
    return 0;
}
