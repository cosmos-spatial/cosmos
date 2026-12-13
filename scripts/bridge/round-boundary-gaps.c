#include "query-test.h"
#include <stddef.h>
#include <string.h>

typedef cosmos_round_boundary_gap gap;
typedef cosmos_round_support item;
typedef cosmos_handle handle;
_Static_assert(sizeof(gap) == 12 && offsetof(gap, lower_nm) == 8, "boundary gap");
#define PAD(x,y,d) {{x,y},{0,0},{0,0},COSMOS_ROUND_POINT,d}
#define EXACT(kind,d) {COSMOS_PLACEMENT_##kind,COSMOS_GAP_EXACT_NM,d}
#define BETWEEN(kind,d) {COSMOS_PLACEMENT_##kind,COSMOS_GAP_BETWEEN_NM,d}
#define BEYOND(kind) {COSMOS_PLACEMENT_##kind,COSMOS_GAP_BEYOND_LIMIT,0}
#define NONE(kind) {COSMOS_PLACEMENT_##kind,COSMOS_GAP_NO_PAIR,0}

static void check(cosmos_context *ctx, handle target, const item *items, uint32_t n, uint32_t limit, const gap *want) {
    gap got[16];
    CHECK(n <= ARRAY_SIZE(got));
    memset(got,0xff,sizeof(got));
    OK(cosmos_v1_round_boundary_gaps(ctx,target,items,n,limit,got));
    for (uint32_t i = 0; i < n; ++i) {
        CHECK(got[i].placement == want[i].placement);
        CHECK(got[i].gap_kind == want[i].gap_kind);
        CHECK(got[i].lower_nm == want[i].lower_nm);
    }
}

static void rectangles(cosmos_context *ctx) {
    const handle outer = rect(ctx,0,0,40,40), hole = rect(ctx,16,16,24,24);
    handle frame;
    OK(cosmos_v1_difference(ctx,outer,hole,&frame));
    const item q[] = {
        PAD(5,20,0), PAD(5,20,2), PAD(5,20,3), PAD(5,20,10),
        PAD(5,20,12), PAD(-2,20,4), PAD(-3,20,2), PAD(20,20,2), PAD(20,20,8),
        PAD(20,20,16), {{6,12},{34,12},{0,0},COSMOS_SEGMENT,6}, PAD(5,20,2)
    };
    /* 倒数第二项最近的是槽身与孔底，离孔壁 1 nm。两个端部到外框均为 3 nm。 */
    const gap want[] = {
        NONE(EMPTY), EXACT(STRICTLY_INSIDE,4), BETWEEN(STRICTLY_INSIDE,3), EXACT(COVERED_WITH_CONTACT,0),
        EXACT(STRADDLES,0), EXACT(TOUCHES,0), EXACT(DISJOINT,2), EXACT(DISJOINT,3), EXACT(TOUCHES,0),
        EXACT(STRADDLES,0), EXACT(STRICTLY_INSIDE,1), EXACT(STRICTLY_INSIDE,4)
    };
    check(ctx,frame,q,ARRAY_SIZE(q),4,want);
    check(ctx,frame,q,ARRAY_SIZE(q),UINT32_MAX,want);
    const gap less[] = {NONE(EMPTY), BEYOND(STRICTLY_INSIDE), BEYOND(STRICTLY_INSIDE), EXACT(COVERED_WITH_CONTACT,0)};
    check(ctx,frame,q,ARRAY_SIZE(less),3,less);
    check(ctx,frame,q,ARRAY_SIZE(less),0,less);
    OK(cosmos_v1_release(ctx,outer));
    OK(cosmos_v1_release(ctx,hole));
    OK(cosmos_v1_release(ctx,frame));
}

static void circular(cosmos_context *ctx) {
    const item pad = PAD(0,0,6);
    handle target;
    OK(cosmos_v1_round_union(ctx,&pad,1,&target));
    const item q[] = {
        {{10,0},{0,0},{0,0},COSMOS_ROUND_CIRCLE,2},
        {{10,0},{-10,0},{0,0},COSMOS_ARC_CCW,2},
        {{-10,0},{10,0},{0,0},COSMOS_ARC_CW,1},
        {{10,0},{-10,0},{0,0},COSMOS_SEGMENT,2},
        {{10,0},{0,0},{0,0},COSMOS_ROUND_CIRCLE,14},
        {{10,0},{0,0},{0,0},COSMOS_ROUND_CIRCLE,20},
        PAD(0,0,6), PAD(0,0,3)
    };
    const gap want[] = {
        EXACT(DISJOINT,6), EXACT(DISJOINT,6), BETWEEN(DISJOINT,6), EXACT(STRADDLES,0),
        EXACT(TOUCHES,0), EXACT(STRADDLES,0), EXACT(COVERED_WITH_CONTACT,0), BETWEEN(STRICTLY_INSIDE,1)
    };
    check(ctx,target,q,ARRAY_SIZE(q),7,want);
    const gap capped[] = {EXACT(DISJOINT,6), EXACT(DISJOINT,6), BEYOND(DISJOINT)};
    check(ctx,target,q,ARRAY_SIZE(capped),6,capped);
    OK(cosmos_v1_release(ctx,target));
}

static void errors(cosmos_context *ctx) {
    const item q[] = {PAD(5,5,2), PAD(5,5,0), {{1,1},{1,1},{0,0},COSMOS_SEGMENT,0}, PAD(INT32_MAX,0,1)};
    const handle board = rect(ctx,0,0,10,10);
    handle empty, point;
    OK(cosmos_v1_round_union(ctx,NULL,0,&empty));
    OK(cosmos_v1_point(ctx,(cosmos_point){0,0},&point));
    const gap missing[] = {NONE(DISJOINT),NONE(EMPTY)};
    check(ctx,empty,q,2,UINT32_MAX,missing);
    OK(cosmos_v1_round_boundary_gaps(ctx,board,NULL,0,5,NULL));
    STATUS(cosmos_v1_round_boundary_gaps(ctx,point,NULL,0,5,NULL),COSMOS_BAD_HANDLE);
    gap out[4], saved[4];
    memset(out,0x9e,sizeof(out));
    memcpy(saved,out,sizeof(out));
    STATUS(cosmos_v1_round_boundary_gaps(ctx,empty,q,4,5,out),COSMOS_BAD_ARGUMENT);
    STATUS(cosmos_v1_round_boundary_gaps(ctx,board,q+3,1,5,out),COSMOS_COORDINATE_OUT_OF_RANGE);
    CHECK(!memcmp(out,saved,sizeof(out)));
    cosmos_cancel *stop;
    OK(cosmos_v1_cancel_open(&stop));
    OK(cosmos_v1_set_cancel(ctx,stop));
    OK(cosmos_v1_cancel_request(stop));
    STATUS(cosmos_v1_round_boundary_gaps(ctx,board,q,2,5,out),COSMOS_CANCELLED);
    STATUS(cosmos_v1_round_boundary_gaps(ctx,board,NULL,0,5,NULL),COSMOS_CANCELLED);
    CHECK(!memcmp(out,saved,sizeof(out)));
    OK(cosmos_v1_set_cancel(ctx,NULL));
    OK(cosmos_v1_cancel_close(stop));
    for (uint32_t i = 3; i < COSMOS_MAX_OBJECTS; ++i)
        OK(cosmos_v1_point(ctx,(cosmos_point){0,0},&point));
    const gap wanted[] = {EXACT(STRICTLY_INSIDE,4),NONE(EMPTY)};
    check(ctx,board,q,2,4,wanted);
    OK(cosmos_v1_release(ctx,board));
    STATUS(cosmos_v1_round_boundary_gaps(ctx,board,q,2,4,out),COSMOS_BAD_HANDLE);
    CHECK(!memcmp(out,saved,sizeof(out)));
}

int main(void) {
    cosmos_context *ctx;
    OK(cosmos_v1_open(&ctx));
    rectangles(ctx);
    circular(ctx);
    errors(ctx);
    OK(cosmos_v1_close(ctx));
    puts("异宽材料整项分类、孔壁和槽身间距、整圆与有向弧、半纳米、满槽与失败保持通过");
    return 0;
}
