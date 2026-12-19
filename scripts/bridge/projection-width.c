#include "query-test.h"

/* 同一圆孔的截面和投影。通过原区间号取回实际最窄铜段的两个端点。 */
static const cosmos_rational axis[] = {{0,0,1},{0,0,1},{1,1,1},{0,0,1}};
static const uint32_t unit[] = {1,1,1,1,1};

static void reject(cosmos_context *ctx, cosmos_handle owner, uint32_t kind, cosmos_status expected) {
    cosmos_projection_minimum r = {19,8,2,3};
    STATUS(cosmos_v1_projection_compare_minimum_width(ctx,owner,kind,5,&r),expected);
    CHECK(r.first_index==19 && r.tie_count==8 && r.order==2 && r.reserved==3);
}

int main(void) {
    cosmos_context *ctx;
    OK(cosmos_v1_open(&ctx));
    const cosmos_handle plane = rect(ctx,-8,-5,8,5);
    const cosmos_handle hole = disk3(ctx);
    cosmos_handle copper, projected, cut;
    OK(cosmos_v1_difference(ctx,plane,hole,&copper));
    OK(cosmos_v1_release(ctx,hole));
    OK(cosmos_v1_release(ctx,plane));
    OK(cosmos_v1_project(ctx,copper,axis,unit,ARRAY_SIZE(unit),&projected));
    OK(cosmos_v1_section_on_line(ctx,copper,axis,unit,ARRAY_SIZE(unit),&cut));
    reject(ctx,copper,COSMOS_WIDTH_OCCUPIED,COSMOS_BAD_HANDLE);
    OK(cosmos_v1_release(ctx,copper));

    cosmos_projection_minimum r;
    OK(cosmos_v1_projection_compare_minimum_width(ctx,cut,COSMOS_WIDTH_OCCUPIED,5,&r));
    CHECK(r.first_index==0 && r.tie_count==2 && r.order==0 && r.reserved==0);
    for (uint32_t side=0; side<2; ++side) {
        const cosmos_projection_endpoint p = {cut,r.first_index,side,0};
        int32_t order = 2;
        OK(cosmos_v1_algebraic_projection_compare_integer(ctx,p,side==0 ? -8 : -3,&order));
        CHECK(order==0);
    }
    OK(cosmos_v1_projection_compare_minimum_width(ctx,cut,COSMOS_WIDTH_INTERNAL_GAP,7,&r));
    CHECK(r.first_index==0 && r.tie_count==1 && r.order==-1 && r.reserved==0);
    OK(cosmos_v1_projection_compare_minimum_width(ctx,projected,COSMOS_WIDTH_OCCUPIED,15,&r));
    CHECK(r.first_index==0 && r.tie_count==1 && r.order==1 && r.reserved==0);
    OK(cosmos_v1_projection_compare_minimum_width(ctx,projected,COSMOS_WIDTH_INTERNAL_GAP,0,&r));
    CHECK(r.first_index==0 && r.tie_count==0 && r.order==0 && r.reserved==0);

    reject(ctx,cut,2,COSMOS_BAD_ARGUMENT);
    STATUS(cosmos_v1_projection_compare_minimum_width(ctx,cut,COSMOS_WIDTH_OCCUPIED,1,NULL),COSMOS_BAD_ARGUMENT);
    cosmos_cancel *stop;
    OK(cosmos_v1_cancel_open(&stop));
    OK(cosmos_v1_set_cancel(ctx,stop));
    OK(cosmos_v1_cancel_request(stop));
    reject(ctx,cut,COSMOS_WIDTH_INTERNAL_GAP,COSMOS_CANCELLED);
    OK(cosmos_v1_set_cancel(ctx,NULL));
    OK(cosmos_v1_cancel_close(stop));
    OK(cosmos_v1_projection_compare_minimum_width(ctx,cut,COSMOS_WIDTH_INTERNAL_GAP,6,&r));
    CHECK(r.tie_count==1 && r.order==0);
    OK(cosmos_v1_release(ctx,cut));
    reject(ctx,cut,COSMOS_WIDTH_OCCUPIED,COSMOS_BAD_HANDLE);
    OK(cosmos_v1_release(ctx,projected));
    OK(cosmos_v1_close(ctx));
    puts("实际截面有两段并列的 5 nm 铜段和一个 6 nm 内部间隙");
    return 0;
}
