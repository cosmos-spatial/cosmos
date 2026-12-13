#include "query-test.h"
#include <stddef.h>
#include <string.h>

typedef cosmos_handle handle;
typedef cosmos_component_location location;
typedef cosmos_location_summary summary;
_Static_assert(sizeof(location) == 40 && offsetof(location, interior) == 8, "location");
_Static_assert(offsetof(location, piece_count) == 32 && sizeof(summary) == 40, "counts");
_Static_assert(sizeof(cosmos_location_piece) == 24, "adjacency");

static location read_point(cosmos_context *ctx, handle h, uint64_t i) {
    location row;
    OK(cosmos_v1_component_location(ctx, h, i, &row));
    for (uint32_t j = 0; j < ARRAY_SIZE(row.reserved); ++j) CHECK(row.reserved[j] == 0);
    if (row.location == COSMOS_INTERIOR) {
        CHECK(row.interior != COSMOS_ABSENT && row.closed != COSMOS_ABSENT);
        CHECK(row.complement == COSMOS_ABSENT && !row.piece_count);
    } else if (row.location == COSMOS_BOUNDARY) {
        CHECK(row.interior == COSMOS_ABSENT && row.closed != COSMOS_ABSENT);
        CHECK(row.complement == COSMOS_ABSENT && row.piece_count);
    } else {
        CHECK(row.location == COSMOS_EXTERIOR && row.interior == COSMOS_ABSENT);
        CHECK(row.closed == COSMOS_ABSENT && row.complement != COSMOS_ABSENT && !row.piece_count);
    }
    return row;
}

static handle query(cosmos_context *ctx, handle h, const cosmos_point *points, uint32_t n, const cosmos_location *want) {
    handle report;
    cosmos_location batch[16];
    CHECK(n <= ARRAY_SIZE(batch));
    OK(cosmos_v1_locate_batch(ctx, h, points, n, n ? batch : NULL));
    OK(cosmos_v1_locate_components(ctx, h, points, n, &report));
    cosmos_shape shape;
    OK(cosmos_v1_shape(ctx, report, &shape));
    CHECK(shape.kind == COSMOS_KIND_LOCATION_REPORT && shape.dimension == COSMOS_DIM_EMPTY);
    CHECK(!shape.edges && !shape.points && !shape.walks && !shape.components);
    summary s;
    OK(cosmos_v1_location_summary(ctx, report, &s));
    CHECK(s.points == n);
    for (uint32_t i = 0; i < n; ++i) {
        cosmos_location direct;
        OK(cosmos_v1_locate(ctx, h, points[i], &direct));
        CHECK(batch[i] == want[i] && direct == want[i]);
        CHECK(read_point(ctx, report, i).location == want[i]);
    }
    return report;
}

static void corner(cosmos_context *ctx) {
    const handle a = rect(ctx, 0, 0, 4, 4), b = rect(ctx, 4, 4, 8, 8);
    handle area;
    OK(cosmos_v1_union(ctx, a, b, &area));
    OK(cosmos_v1_release(ctx, a));
    OK(cosmos_v1_release(ctx, b));
    const cosmos_point points[] = {{2,2},{4,4},{6,6},{4,4},{2,7}};
    const cosmos_location want[] = {COSMOS_INTERIOR,COSMOS_BOUNDARY,COSMOS_INTERIOR,COSMOS_BOUNDARY,COSMOS_EXTERIOR};
    const handle report = query(ctx, area, points, ARRAY_SIZE(points), want);
    OK(cosmos_v1_release(ctx, area));
    summary s;
    OK(cosmos_v1_location_summary(ctx, report, &s));
    CHECK(s.interiors == 2 && s.closed == 1 && s.pieces == 8 && !s.holes);
    const location x = read_point(ctx, report, 0), y = read_point(ctx, report, 2);
    CHECK(x.interior != y.interior && x.closed == y.closed);
    CHECK(read_point(ctx, report, 1).piece_count == 4 && read_point(ctx, report, 3).piece_count == 4);
    uint32_t ids[4], again[4];
    OK(cosmos_v1_location_hits(ctx, report, 1, 0, 4, ids));
    OK(cosmos_v1_location_hits(ctx, report, 3, 0, 2, again));
    OK(cosmos_v1_location_hits(ctx, report, 3, 2, 2, again + 2));
    CHECK(!memcmp(ids, again, sizeof(ids)));
    unsigned left = 0;
    for (uint32_t i = 0; i < 4; ++i) {
        CHECK(ids[i] < s.pieces && (!i || ids[i-1] < ids[i]));
        cosmos_location_piece piece;
        OK(cosmos_v1_location_piece(ctx, report, ids[i], &piece));
        CHECK(piece.closed == x.closed && !piece.complement);
        CHECK(piece.interior == x.interior || piece.interior == y.interior);
        if (piece.interior == x.interior) ++left;
    }
    CHECK(left == 2);
    OK(cosmos_v1_release(ctx, report));
}

static void holes(cosmos_context *ctx) {
    const cosmos_round_support outer = {{0,0},{0,0},{0,0},COSMOS_ROUND_POINT,30};
    const cosmos_round_support drill[] = {
        {{-3,0},{0,0},{0,0},COSMOS_ROUND_POINT,6}, {{3,0},{0,0},{0,0},COSMOS_ROUND_POINT,6}
    };
    handle area;
    OK(cosmos_v1_round_boolean(ctx, COSMOS_DIFFERENCE, &outer, 1, drill, 2, &area));
    const cosmos_point points[] = {{-3,0},{3,0},{0,0},{0,15},{0,12},{16,0},{0,0}};
    const cosmos_location want[] = {
        COSMOS_EXTERIOR,COSMOS_EXTERIOR,COSMOS_BOUNDARY,COSMOS_BOUNDARY,
        COSMOS_INTERIOR,COSMOS_EXTERIOR,COSMOS_BOUNDARY
    };
    const handle h = query(ctx, area, points, ARRAY_SIZE(points), want);
    const handle directory = query(ctx, area, NULL, 0, NULL);
    OK(cosmos_v1_release(ctx, area));
    summary s;
    OK(cosmos_v1_location_summary(ctx, directory, &s));
    CHECK(!s.points && s.pieces && s.holes == 2 && s.interiors == 1 && s.closed == 1);
    cosmos_location_piece part;
    OK(cosmos_v1_location_piece(ctx, directory, 0, &part));
    STATUS(cosmos_v1_location_hits(ctx, directory, 0, 0, 0, NULL), COSMOS_RANGE);
    OK(cosmos_v1_release(ctx, directory));
    OK(cosmos_v1_location_summary(ctx, h, &s));
    const uint64_t x = read_point(ctx, h, 0).complement, y = read_point(ctx, h, 1).complement;
    CHECK(s.holes == 2 && x && y && x != y && x <= 2 && y <= 2);
    CHECK(!read_point(ctx, h, 5).complement && read_point(ctx, h, 2).piece_count == 4);
    uint32_t ids[4];
    OK(cosmos_v1_location_hits(ctx, h, 2, 0, 4, ids));
    unsigned first = 0;
    for (uint32_t i = 0; i < 4; ++i) {
        CHECK(!i || ids[i-1] < ids[i]);
        OK(cosmos_v1_location_piece(ctx, h, ids[i], &part));
        CHECK(part.complement == x || part.complement == y);
        if (part.complement == x) ++first;
    }
    CHECK(first == 2);
    OK(cosmos_v1_location_hits(ctx, h, 2, 4, 0, NULL));
    OK(cosmos_v1_location_hits(ctx, h, 0, 0, 0, NULL));
    STATUS(cosmos_v1_location_hits(ctx, h, 0, 1, 0, NULL), COSMOS_RANGE);
    STATUS(cosmos_v1_location_hits(ctx, h, 2, UINT64_MAX, 1, ids), COSMOS_RANGE);
    STATUS(cosmos_v1_location_hits(ctx, h, 2, 1, 4, ids), COSMOS_RANGE);
    STATUS(cosmos_v1_location_piece(ctx, h, s.pieces, &part), COSMOS_RANGE);
    OK(cosmos_v1_release(ctx, h));
    STATUS(cosmos_v1_location_summary(ctx, h, &s), COSMOS_BAD_HANDLE);
}

static void empty_and_failures(cosmos_context *ctx) {
    const cosmos_point points[] = {{0,0},{9,0},{12,0}};
    const cosmos_location empty_sides[] = {COSMOS_EXTERIOR,COSMOS_EXTERIOR,COSMOS_EXTERIOR};
    handle empty;
    OK(cosmos_v1_round_union(ctx, NULL, 0, &empty));
    const handle none = query(ctx, empty, points, 3, empty_sides);
    OK(cosmos_v1_release(ctx, empty));
    summary s;
    OK(cosmos_v1_location_summary(ctx, none, &s));
    CHECK(s.points == 3 && !s.holes && !s.interiors && !s.closed && !s.pieces);
    CHECK(!read_point(ctx, none, 1).complement);
    OK(cosmos_v1_release(ctx, none));

    const cosmos_round_support pad = {{0,0},{0,0},{0,0},COSMOS_ROUND_POINT,18};
    handle disk, h, out = 73, last = 0;
    OK(cosmos_v1_round_union(ctx, &pad, 1, &disk));
    OK(cosmos_v1_locate_components(ctx, disk, points, 3, &h));
    cosmos_location dest[] = {17,18,19};
    const cosmos_point bad[] = {{0,0},{9,0},{INT32_MAX,0}};
    STATUS(cosmos_v1_locate_batch(ctx, disk, bad, 3, dest), COSMOS_COORDINATE_OUT_OF_RANGE);
    STATUS(cosmos_v1_locate_components(ctx, disk, bad, 3, &out), COSMOS_COORDINATE_OUT_OF_RANGE);
    STATUS(cosmos_v1_locate_batch(ctx, h, NULL, 0, NULL), COSMOS_BAD_HANDLE);
    STATUS(cosmos_v1_locate_components(ctx, h, points, 3, &out), COSMOS_BAD_HANDLE);
    CHECK(out == 73 && dest[0] == 17 && dest[1] == 18 && dest[2] == 19);
    location saved = {0};
    saved.closed = 86;
    STATUS(cosmos_v1_component_location(ctx, h, 3, &saved), COSMOS_RANGE);
    CHECK(saved.closed == 86);
    uint32_t ids[3] = {65,66,67};
    STATUS(cosmos_v1_location_hits(ctx, h, 1, 0, 3, ids), COSMOS_RANGE);
    CHECK(ids[0] == 65 && ids[1] == 66 && ids[2] == 67);
    cosmos_cancel *stop;
    OK(cosmos_v1_cancel_open(&stop));
    OK(cosmos_v1_set_cancel(ctx, stop));
    OK(cosmos_v1_cancel_request(stop));
    STATUS(cosmos_v1_locate_batch(ctx, disk, points, 3, dest), COSMOS_CANCELLED);
    STATUS(cosmos_v1_locate_components(ctx, disk, points, 3, &out), COSMOS_CANCELLED);
    CHECK(out == 73 && dest[0] == 17 && dest[1] == 18 && dest[2] == 19);
    OK(cosmos_v1_location_summary(ctx, h, &s));
    CHECK(s.points == 3 && read_point(ctx, h, 1).piece_count == 2);
    OK(cosmos_v1_location_hits(ctx, h, 1, 0, 2, ids));
    CHECK(ids[0] < ids[1]);
    OK(cosmos_v1_set_cancel(ctx, NULL));
    OK(cosmos_v1_cancel_close(stop));
    for (uint32_t i = 2; i < COSMOS_MAX_OBJECTS; ++i)
        OK(cosmos_v1_point(ctx, (cosmos_point){0,0}, &last));
    STATUS(cosmos_v1_locate_components(ctx, disk, points, 3, &out), COSMOS_LIMIT);
    CHECK(out == 73);
    OK(cosmos_v1_locate_batch(ctx, disk, points, 3, dest));
    CHECK(dest[0] == COSMOS_INTERIOR && dest[1] == COSMOS_BOUNDARY && dest[2] == COSMOS_EXTERIOR);
    OK(cosmos_v1_release(ctx, disk));
    OK(cosmos_v1_release(ctx, h));
}

int main(void) {
    cosmos_context *ctx;
    OK(cosmos_v1_open(&ctx));
    corner(ctx);
    holes(ctx);
    empty_and_failures(ctx);
    OK(cosmos_v1_close(ctx));
    puts("普通与代数区域批量定位、点接触、双孔相切、全部命中、满槽三态和独立释放通过");
    return 0;
}
