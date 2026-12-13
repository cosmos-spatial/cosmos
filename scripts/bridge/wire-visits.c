#include "query-test.h"

static cosmos_handle path(cosmos_context *ctx, const cosmos_fragment segments[2]) {
    const cosmos_exact_contour contours[] = {{0,1,COSMOS_CONTOUR_OPEN},{1,1,COSMOS_CONTOUR_OPEN}};
    cosmos_handle h;
    OK(cosmos_v1_wire(ctx, segments, 2, contours, 2, &h));
    return h;
}

static cosmos_wire_visit read_visit(cosmos_context *ctx, cosmos_handle h, uint64_t i) {
    cosmos_wire_visit v;
    OK(cosmos_v1_wire_visit(ctx, h, i, &v));
    CHECK(v.reserved == 0 && v.middle.reserved[0] == 0);
    CHECK(v.coordinates[0].owner == h && v.coordinates[0].row == i);
    return v;
}

/* 矩形共边样例的坐标均为整纳米。逐项核实表达式退化为有理常量比。 */
static int64_t coefficient(cosmos_context *ctx, cosmos_scalar x, uint32_t part) {
    cosmos_rational q;
    uint32_t words[2];
    OK(cosmos_v1_scalar_words(ctx, x, part, 0, NULL, 0, &q));
    CHECK(q.numerator_words <= 1 && q.denominator_words == 1);
    OK(cosmos_v1_scalar_words(ctx, x, part, 0, words, 2, &q));
    CHECK(words[q.numerator_words] == 1);
    return q.sign == 0 ? 0 : (int64_t)q.sign * words[0];
}

static void coordinate(cosmos_context *ctx, cosmos_scalar x, int expected) {
    cosmos_scalar_info info;
    OK(cosmos_v1_scalar_info(ctx, x, &info));
    CHECK(info.form == COSMOS_SCALAR_GENERAL && info.source_roots == 0);
    CHECK(coefficient(ctx, x, COSMOS_WEIGHT) == 0 || coefficient(ctx, x, COSMOS_RADICAND) == 0);
    const int64_t d = coefficient(ctx, x, COSMOS_DENOMINATOR);
    CHECK(d != 0 && coefficient(ctx, x, COSMOS_CONSTANT) == expected * d);
}

static void repeated_edge(cosmos_context *ctx) {
    const cosmos_fragment segments[] = {
        {{0,0},{8,0},{0,0},COSMOS_SEGMENT}, {{8,0},{0,0},{0,0},COSMOS_SEGMENT}
    };
    const cosmos_handle line = path(ctx, segments), box = rect(ctx, 0, 0, 8, 8);
    cosmos_handle h, out = 95;
    STATUS(cosmos_v1_trace_wire_visits(ctx, box, line, &out), COSMOS_BAD_HANDLE);
    CHECK(out == 95);
    OK(cosmos_v1_trace_wire_visits(ctx, line, box, &h));
    cosmos_shape shape;
    OK(cosmos_v1_shape(ctx, h, &shape));
    CHECK(shape.kind == COSMOS_KIND_WIRE_VISIT_REPORT && shape.dimension == -1 && shape.edges == 0);
    cosmos_wire_visit_summary s;
    STATUS(cosmos_v1_wire_visit_summary(ctx, line, &s), COSMOS_BAD_HANDLE);
    OK(cosmos_v1_release(ctx, line));
    OK(cosmos_v1_release(ctx, box));
    OK(cosmos_v1_wire_visit_summary(ctx, h, &s));
    CHECK(s.sources == 2 && s.visits == 2 && s.rows == 1 && s.wire_edges == 1);
    CHECK(s.pieces == 4 && s.interiors == 1 && s.closed == 1 && s.holes == 0);
    cosmos_wire_visit_range range;
    cosmos_wire_visit rows[2];
    for (uint32_t i = 0; i < 2; ++i) {
        OK(cosmos_v1_wire_visit_range(ctx, h, i, &range));
        CHECK(range.first == i && range.count == 1);
        rows[i] = read_visit(ctx, h, i);
        const cosmos_wire_visit v = rows[i];
        CHECK(v.kind == COSMOS_SEGMENT && v.row == 0 && v.source == i && v.reversed == i);
        CHECK(v.material_on_left == 1-i && v.wire_edge == 0 && v.subinterval == 0);
        CHECK(v.middle.location == COSMOS_BOUNDARY && v.middle.piece_count == 1);
        CHECK(v.middle.closed == 0 && v.middle.interior == COSMOS_ABSENT);
        for (uint32_t end = 0; end < 2; ++end) {
            coordinate(ctx, v.coordinates[end*2], i == end ? 0 : 8);
            CHECK(v.endpoints[end].piece_count == 2);
            uint64_t x, y;
            OK(cosmos_v1_wire_visit_hit(ctx, h, i, end, 0, &x));
            OK(cosmos_v1_wire_visit_hit(ctx, h, i, end, 1, &y));
            CHECK(x < y && (x == v.piece || y == v.piece));
        }
    }
    CHECK(rows[0].piece == rows[1].piece);
    cosmos_location_piece p;
    OK(cosmos_v1_location_piece(ctx, h, rows[0].piece, &p));
    CHECK(p.interior == 0 && p.closed == 0 && p.complement == 0);
    STATUS(cosmos_v1_wire_visit_hit(ctx, h, 0, 2, 0, &out), COSMOS_RANGE);
    STATUS(cosmos_v1_wire_visit_hit(ctx, h, 0, 0, 2, &out), COSMOS_RANGE);
    CHECK(out == 95);
    STATUS(cosmos_v1_wire_visit_range(ctx, h, 2, &range), COSMOS_RANGE);
    CHECK(range.first == 1 && range.count == 1);
    STATUS(cosmos_v1_wire_visit(ctx, h, UINT64_MAX, &rows[1]), COSMOS_RANGE);
    CHECK(rows[1].source == 1);
    cosmos_component_location loc;
    STATUS(cosmos_v1_component_location(ctx, h, 0, &loc), COSMOS_BAD_HANDLE);
    cosmos_scalar_info info;
    cosmos_scalar x = rows[0].coordinates[0];
    x.row = UINT64_MAX;
    STATUS(cosmos_v1_scalar_info(ctx, x, &info), COSMOS_RANGE);
    OK(cosmos_v1_release(ctx, h));
    STATUS(cosmos_v1_scalar_info(ctx, rows[0].coordinates[0], &info), COSMOS_BAD_HANDLE);
}

static cosmos_handle pad(cosmos_context *ctx, uint32_t d) {
    const cosmos_round_support pad_input = {{0,0},{0,0},{0,0},COSMOS_ROUND_POINT,d};
    cosmos_handle h;
    OK(cosmos_v1_round_union(ctx, &pad_input, 1, &h));
    return h;
}

static void hole(cosmos_context *ctx) {
    const cosmos_fragment arcs[] = {
        {{5,0},{-5,0},{0,0},COSMOS_ARC_CCW}, {{-3,4},{3,4},{0,0},COSMOS_ARC_CW}
    };
    const cosmos_handle wire = path(ctx, arcs), outer = pad(ctx, 20), inner = pad(ctx, 10);
    cosmos_handle ring, h, out = 67;
    OK(cosmos_v1_difference(ctx, outer, inner, &ring));
    OK(cosmos_v1_trace_wire_visits(ctx, wire, ring, &h));
    cosmos_cancel *stop;
    OK(cosmos_v1_cancel_open(&stop));
    OK(cosmos_v1_set_cancel(ctx, stop));
    OK(cosmos_v1_cancel_request(stop));
    STATUS(cosmos_v1_trace_wire_visits(ctx, wire, ring, &out), COSMOS_CANCELLED);
    CHECK(out == 67);
    OK(cosmos_v1_release(ctx, wire));
    OK(cosmos_v1_release(ctx, ring));
    OK(cosmos_v1_release(ctx, inner));
    OK(cosmos_v1_release(ctx, outer));
    cosmos_wire_visit_summary s;
    OK(cosmos_v1_wire_visit_summary(ctx, h, &s));
    CHECK(s.visits == 6 && s.rows == 4 && s.holes == 1);
    for (uint32_t i = 0; i < 6; ++i) {
        const cosmos_wire_visit v = read_visit(ctx, h, i);
        CHECK(v.kind == (uint32_t)(i < 4 ? COSMOS_ARC_CCW : COSMOS_ARC_CW));
        CHECK(v.material_on_left == (uint32_t)(i >= 4));
        cosmos_location_piece p;
        OK(cosmos_v1_location_piece(ctx, h, v.piece, &p));
        CHECK(p.complement == 1);
        cosmos_scalar_info info;
        OK(cosmos_v1_scalar_info(ctx, v.carrier[2], &info));
        CHECK(info.form == COSMOS_SCALAR_GENERAL);
    }
    OK(cosmos_v1_release(ctx, h));
    OK(cosmos_v1_set_cancel(ctx, NULL));
    OK(cosmos_v1_cancel_close(stop));
}

static void crossing(cosmos_context *ctx) {
    const cosmos_fragment segments[] = {
        {{-9,0},{9,0},{0,0},COSMOS_SEGMENT}, {{9,3},{-9,3},{0,0},COSMOS_SEGMENT}
    };
    const cosmos_handle wire = path(ctx, segments), disk = pad(ctx, 6);
    cosmos_handle h;
    OK(cosmos_v1_trace_wire_visits(ctx, wire, disk, &h));
    cosmos_wire_visit_range tangent;
    OK(cosmos_v1_wire_visit_range(ctx, h, 1, &tangent));
    CHECK(tangent.first == 3 && tangent.count == 2);
    cosmos_wire_visit v = read_visit(ctx, h, 1);
    CHECK(v.middle.location == COSMOS_INTERIOR && v.middle.interior == 0 && v.middle.closed == 0);
    CHECK(v.piece == COSMOS_ABSENT && v.material_on_left == 0);
    v = read_visit(ctx, h, tangent.first);
    CHECK(v.middle.location == COSMOS_EXTERIOR && v.middle.complement == 0);
    CHECK(v.endpoints[1].location == COSMOS_BOUNDARY);
    v = read_visit(ctx, h, tangent.first + 1);
    CHECK(v.middle.location == COSMOS_EXTERIOR && v.endpoints[0].location == COSMOS_BOUNDARY);
    OK(cosmos_v1_release(ctx, h));
    OK(cosmos_v1_release(ctx, wire));
    OK(cosmos_v1_release(ctx, disk));
}

int main(void) {
    cosmos_context *ctx;
    OK(cosmos_v1_open(&ctx));
    repeated_edge(ctx);
    hole(ctx);
    crossing(ctx);
    OK(cosmos_v1_close(ctx));
    puts("原序经过的重走、共边顶点、孔壁弧向、穿越和相切归属通过");
    return 0;
}
