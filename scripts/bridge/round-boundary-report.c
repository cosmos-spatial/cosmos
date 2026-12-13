#include "query-test.h"
#include <stddef.h>
#include <string.h>

typedef cosmos_handle handle;
typedef cosmos_round_support item;
typedef cosmos_round_boundary_hit hit;
typedef cosmos_round_boundary_row row;
typedef cosmos_round_boundary_summary summary;
_Static_assert(sizeof(summary) == 16 && offsetof(summary,limit_nm) == 8, "summary");
_Static_assert(sizeof(row) == 16 && offsetof(row,placement) == 8, "row");
_Static_assert(sizeof(hit) == 48 && offsetof(hit,gap_kind) == 32 && offsetof(hit,reserved) == 44, "hit");
#define PAD(x,y,d) {{x,y},{0,0},{0,0},COSMOS_ROUND_POINT,d}

static handle trace(cosmos_context *ctx, handle region, const item *items, uint32_t n, uint32_t limit) {
    handle h;
    OK(cosmos_v1_trace_round_boundary(ctx,region,items,n,limit,&h));
    cosmos_shape s;
    OK(cosmos_v1_shape(ctx,h,&s));
    CHECK(s.kind == COSMOS_KIND_ROUND_BOUNDARY_REPORT && s.dimension == COSMOS_DIM_EMPTY);
    CHECK(!s.edges && !s.points && !s.walks && !s.components);
    summary info;
    OK(cosmos_v1_round_boundary_summary(ctx,h,&info));
    CHECK(info.count == n && info.limit_nm == limit && !info.reserved);
    cosmos_location_summary endpoints;
    OK(cosmos_v1_location_summary(ctx,h,&endpoints));
    CHECK(endpoints.points == 2*(uint64_t)n);
    return h;
}

static hit read_hit(cosmos_context *ctx, handle h, uint64_t i, uint64_t k) {
    hit v;
    OK(cosmos_v1_round_boundary_hit(ctx,h,i,k,&v));
    CHECK(!v.reserved && v.enters_interior <= 1);
    cosmos_location_piece p;
    OK(cosmos_v1_location_piece(ctx,h,v.piece,&p));
    CHECK(p.interior == v.interior && p.closed == v.closed && p.complement == v.complement);
    return v;
}

static void slot(cosmos_context *ctx) {
    const handle outer = rect(ctx,0,0,40,40), hole = rect(ctx,16,16,24,24);
    handle target;
    OK(cosmos_v1_difference(ctx,outer,hole,&target));
    const item q[] = {
        {{6,12},{34,12},{0,0},COSMOS_SEGMENT,6}, PAD(20,20,8), PAD(20,20,10), PAD(20,20,7),
        PAD(16,16,0), PAD(20,20,8)
    };
    const handle h = trace(ctx,target,q,ARRAY_SIZE(q),1);
    OK(cosmos_v1_release(ctx,target));
    OK(cosmos_v1_release(ctx,hole));
    OK(cosmos_v1_release(ctx,outer));
    const unsigned placement[] = {
        COSMOS_PLACEMENT_STRICTLY_INSIDE, COSMOS_PLACEMENT_TOUCHES, COSMOS_PLACEMENT_STRADDLES,
        COSMOS_PLACEMENT_DISJOINT, COSMOS_PLACEMENT_EMPTY, COSMOS_PLACEMENT_TOUCHES
    };
    const unsigned counts[] = {3,4,4,4,0,4};
    for (uint32_t i = 0; i < ARRAY_SIZE(q); ++i) {
        row details;
        OK(cosmos_v1_round_boundary_row(ctx,h,i,&details));
        CHECK(details.placement == placement[i] && !details.reserved && details.hit_count == counts[i]);
        uint64_t previous = 0;
        for (uint64_t k = 0; k < details.hit_count; ++k) {
            const hit v = read_hit(ctx,h,i,k);
            CHECK((!k || previous < v.piece) && v.complement == 1);
            CHECK(v.enters_interior == (uint32_t)(i == 2));
            CHECK(v.gap_kind == (uint32_t)(i == 3 ? COSMOS_GAP_BETWEEN_NM : COSMOS_GAP_EXACT_NM));
            CHECK(v.lower_nm == (uint32_t)(i == 0));
            if (i == 5) CHECK(read_hit(ctx,h,1,k).piece == v.piece);
            previous = v.piece;
        }
    }
    /* 槽到孔底边及左右两条闭边的下端点均为 1 nm。零径项仍定位到角点。 */
    for (uint64_t i = 8; i <= 9; ++i) {
        cosmos_component_location p;
        OK(cosmos_v1_component_location(ctx,h,i,&p));
        CHECK(p.location == COSMOS_BOUNDARY && p.piece_count == 2);
        uint32_t ids[2];
        OK(cosmos_v1_location_hits(ctx,h,i,0,2,ids));
        CHECK(ids[0] < ids[1]);
    }
    hit saved;
    memset(&saved,0x53,sizeof(saved));
    hit copy = saved;
    STATUS(cosmos_v1_round_boundary_hit(ctx,h,0,3,&saved),COSMOS_RANGE);
    STATUS(cosmos_v1_round_boundary_hit(ctx,h,UINT64_MAX,0,&saved),COSMOS_RANGE);
    STATUS(cosmos_v1_round_boundary_hit(ctx,h,1,UINT64_MAX,&saved),COSMOS_RANGE);
    CHECK(!memcmp(&copy,&saved,sizeof(copy)));
    OK(cosmos_v1_release(ctx,h));
    STATUS(cosmos_v1_round_boundary_hit(ctx,h,0,0,&saved),COSMOS_BAD_HANDLE);
}

static void circles(cosmos_context *ctx) {
    const item pad = PAD(0,0,6);
    handle target;
    OK(cosmos_v1_round_union(ctx,&pad,1,&target));
    const item q[] = {
        {{10,0},{0,0},{0,0},COSMOS_ROUND_CIRCLE,14},
        {{10,0},{0,0},{0,0},COSMOS_ROUND_CIRCLE,20},
        {{3,0},{0,3},{0,0},COSMOS_ARC_CCW,2},
        {{3,0},{0,0},{0,0},COSMOS_SEGMENT,2}
    };
    const handle h = trace(ctx,target,q,ARRAY_SIZE(q),0);
    const handle directory = trace(ctx,target,NULL,0,UINT32_MAX);
    OK(cosmos_v1_release(ctx,target));
    cosmos_location_summary s;
    OK(cosmos_v1_location_summary(ctx,directory,&s));
    CHECK(!s.points && s.pieces == 2 && s.interiors == 1);
    row r = {91,88,0};
    STATUS(cosmos_v1_round_boundary_row(ctx,directory,0,&r),COSMOS_RANGE);
    CHECK(r.hit_count == 91 && r.placement == 88);
    OK(cosmos_v1_release(ctx,directory));
    for (uint32_t i = 0; i < 2; ++i) {
        OK(cosmos_v1_round_boundary_row(ctx,h,i,&r));
        CHECK(r.hit_count == 2);
        for (uint64_t k = 0; k < 2; ++k) {
            const hit v = read_hit(ctx,h,i,k);
            CHECK(v.piece == k && v.enters_interior == i && !v.lower_nm && v.gap_kind == COSMOS_GAP_EXACT_NM);
        }
    }
    const cosmos_location want[] = {COSMOS_EXTERIOR,COSMOS_EXTERIOR,COSMOS_EXTERIOR,COSMOS_EXTERIOR,
        COSMOS_BOUNDARY,COSMOS_BOUNDARY,COSMOS_BOUNDARY,COSMOS_INTERIOR};
    for (uint32_t i = 0; i < ARRAY_SIZE(want); ++i) {
        cosmos_component_location p;
        OK(cosmos_v1_component_location(ctx,h,i,&p));
        CHECK(p.location == want[i]);
    }
    OK(cosmos_v1_release(ctx,h));
}

static void failures(cosmos_context *ctx) {
    const item q[] = {PAD(5,5,2),PAD(6,6,0),PAD(INT32_MAX,0,2)};
    handle empty, points, out = 97, last;
    OK(cosmos_v1_round_union(ctx,NULL,0,&empty));
    const handle h = trace(ctx,empty,q,2,7);
    OK(cosmos_v1_locate_components(ctx,empty,NULL,0,&points));
    summary info;
    STATUS(cosmos_v1_round_boundary_summary(ctx,points,&info),COSMOS_BAD_HANDLE);
    STATUS(cosmos_v1_trace_round_boundary(ctx,h,NULL,0,7,&out),COSMOS_BAD_HANDLE);
    STATUS(cosmos_v1_trace_round_boundary(ctx,empty,q,3,7,&out),COSMOS_COORDINATE_OUT_OF_RANGE);
    CHECK(out == 97);
    cosmos_cancel *stop;
    OK(cosmos_v1_cancel_open(&stop));
    OK(cosmos_v1_set_cancel(ctx,stop));
    OK(cosmos_v1_cancel_request(stop));
    STATUS(cosmos_v1_trace_round_boundary(ctx,empty,q,2,7,&out),COSMOS_CANCELLED);
    OK(cosmos_v1_round_boundary_summary(ctx,h,&info));
    CHECK(info.count == 2 && info.limit_nm == 7);
    row details;
    OK(cosmos_v1_round_boundary_row(ctx,h,0,&details));
    CHECK(details.placement == COSMOS_PLACEMENT_DISJOINT && !details.hit_count);
    cosmos_component_location p;
    OK(cosmos_v1_component_location(ctx,h,3,&p));
    CHECK(p.location == COSMOS_EXTERIOR && !p.complement);
    OK(cosmos_v1_release(ctx,points));
    OK(cosmos_v1_set_cancel(ctx,NULL));
    OK(cosmos_v1_cancel_close(stop));
    for (uint32_t i = 2; i < COSMOS_MAX_OBJECTS; ++i)
        OK(cosmos_v1_point(ctx,(cosmos_point){0,0},&last));
    STATUS(cosmos_v1_trace_round_boundary(ctx,empty,q,2,7,&out),COSMOS_LIMIT);
    CHECK(out == 97);
    OK(cosmos_v1_round_boundary_row(ctx,h,1,&details));
    CHECK(details.placement == COSMOS_PLACEMENT_EMPTY && !details.hit_count);
}

int main(void) {
    cosmos_context *ctx;
    OK(cosmos_v1_open(&ctx));
    slot(ctx);
    circles(ctx);
    failures(ctx);
    OK(cosmos_v1_close(ctx));
    puts("限距原片、进入与仅触及、首尾归属、独立释放、空批和失败保持通过");
    return 0;
}
