/* 同一批板材、孔中焊盘、走线及远处焊盘。所有尺寸按纳米给出。 */
#include "query-test.h"

_Static_assert(sizeof(cosmos_scene_object) == 16 && sizeof(cosmos_scene_rule) == 24, "scene input");
_Static_assert(sizeof(cosmos_scene_pair) == 112 && sizeof(cosmos_scene_info) == 32, "scene output");

static cosmos_handle pad(cosmos_context *ctx, int x, int y, uint32_t d) {
    const cosmos_disk p = {{x,y},d};
    cosmos_handle value;
    OK(cosmos_v1_disk_union(ctx, &p, 1, &value));
    return value;
}

static cosmos_handle plate(cosmos_context *ctx) {
    const cosmos_handle outer = rect(ctx,0,0,40,40), hole = rect(ctx,10,10,30,30);
    cosmos_handle value;
    OK(cosmos_v1_difference(ctx, outer, hole, &value));
    OK(cosmos_v1_release(ctx, outer));
    OK(cosmos_v1_release(ctx, hole));
    return value;
}

static void exact(cosmos_context *ctx, cosmos_handle h, uint64_t nm) {
    int32_t order = 12;
    cosmos_distance_pair pair;
    OK(cosmos_v1_compare_distance(ctx,h,nm,&order));
    CHECK(order == 0);
    OK(cosmos_v1_distance_pair(ctx,h,&pair));
    CHECK(pair.nodes > 0 && pair.roots[0][0] < pair.nodes);
    OK(cosmos_v1_release(ctx,h));
}

static void board(cosmos_context *ctx) {
    const cosmos_round_support trace = {{12,14},{28,14},{0,0},COSMOS_SEGMENT,4};
    cosmos_handle wire;
    OK(cosmos_v1_round_union(ctx,&trace,1,&wire));
    const cosmos_scene_object objects[] = {
        {500,plate(ctx)}, {88,pad(ctx,20,20,8)}, {5,wire}, {77,pad(ctx,5,20,6)}, {UINT64_MAX,pad(ctx,100,20,4)}
    };
    const cosmos_scene_rule rules[] = {
        {COSMOS_SCENE_ALL,COSMOS_SCENE_ALL,COSMOS_SCENE_CLEARANCE,0,7},
        {0,3,COSMOS_SCENE_COVERS,0,2},
        {COSMOS_SCENE_ALL,COSMOS_SCENE_ALL,COSMOS_SCENE_DISJOINT,0,0},
        {COSMOS_SCENE_ALL,COSMOS_SCENE_ALL,COSMOS_SCENE_NO_COMMON_INTERIOR,0,0},
        {0,3,COSMOS_SCENE_COVERS,0,3}, {3,0,COSMOS_SCENE_CONTAINS_IN_INTERIOR,0,0},
        {0,1,COSMOS_SCENE_COVERS,0,0}, {0,4,COSMOS_SCENE_COVERS,0,0},
        {1,2,COSMOS_SCENE_DISJOINT,0,0}, {1,2,COSMOS_SCENE_DISJOINT,0,0},
        {0,3,COSMOS_SCENE_CONTAINS_IN_INTERIOR,0,0},
        {COSMOS_SCENE_ALL,COSMOS_SCENE_ALL,COSMOS_SCENE_CLEARANCE,0,0},
        {4,2,COSMOS_SCENE_DISJOINT,0,0}
    };
    cosmos_handle h;
    OK(cosmos_v1_query_scene(ctx,objects,ARRAY_SIZE(objects),rules,ARRAY_SIZE(rules),3,&h));
    cosmos_shape shape;
    OK(cosmos_v1_shape(ctx,h,&shape));
    CHECK(shape.kind == COSMOS_KIND_SCENE);
    for (uint32_t i=0; i<ARRAY_SIZE(objects); ++i) OK(cosmos_v1_release(ctx,objects[i].material));

    cosmos_scene_info info;
    OK(cosmos_v1_scene_info(ctx,h,&info));
    CHECK(info.objects == 5 && info.rules == 13 && info.radius_nm == 3);
    CHECK(info.pairs == 7 && info.conflicts == 15 && info.candidates < 10);
    const uint32_t sources[][2] = {{0,1},{0,2},{0,3},{0,4},{1,2},{2,3},{2,4}};
    const uint32_t starts[] = {0,2,4,9,10,14,15,15};
    const uint32_t violations[] = {0,6,0,2,0,2,3,4,5,7,0,2,8,9,0};
    for (uint32_t i=0; i<info.pairs; ++i) {
        cosmos_scene_pair p;
        OK(cosmos_v1_scene_pair(ctx,h,i,&p));
        for (uint32_t k=0; k<2; ++k) {
            CHECK(p.indices[k] == sources[i][k] && p.ids[k] == objects[sources[i][k]].id);
        }
        CHECK(p.conflicts == starts[i+1]-starts[i]);
        CHECK(p.neighbor == (uint32_t)(i==1 || i==2 || i==4));
        if (i==2) CHECK(p.relation.contains_in_interior && p.boundary_witness);
        if (i==4) CHECK(p.relation.touches && p.relation.intersection_dimension == COSMOS_DIM_POINT);
        for (uint32_t j=0; j<p.conflicts; ++j) {
            uint32_t source;
            cosmos_scene_rule recorded;
            OK(cosmos_v1_scene_conflict(ctx,h,i,j,&source));
            CHECK(source == violations[starts[i]+j]);
            OK(cosmos_v1_scene_rule(ctx,h,source,&recorded));
            CHECK(recorded.left == rules[source].left && recorded.right == rules[source].right);
            CHECK(recorded.kind == rules[source].kind && recorded.limit_nm == rules[source].limit_nm);
        }
    }
    cosmos_scene_object_info item;
    OK(cosmos_v1_scene_object(ctx,h,2,&item));
    CHECK(item.id == 5 && item.incident_count == 4);
    const uint32_t indices[] = {1,4,5,6};
    uint32_t row = UINT32_MAX;
    for (uint32_t j=0; j<item.incident_count; ++j) {
        OK(cosmos_v1_scene_incident(ctx,h,2,j,&row));
        CHECK(row == indices[j]);
    }
    STATUS(cosmos_v1_scene_incident(ctx,h,2,4,&row),COSMOS_RANGE);
    CHECK(row == 6);
    STATUS(cosmos_v1_scene_conflict(ctx,h,6,0,&row),COSMOS_RANGE);
    CHECK(row == 6);
    cosmos_handle gap, margin, touch, absent = 71;
    OK(cosmos_v1_scene_witness(ctx,h,0,COSMOS_SCENE_MATERIAL,&gap));
    OK(cosmos_v1_scene_witness(ctx,h,2,COSMOS_SCENE_BOUNDARY,&margin));
    OK(cosmos_v1_scene_witness(ctx,h,4,COSMOS_SCENE_MATERIAL,&touch));
    OK(cosmos_v1_scene_witness(ctx,h,4,COSMOS_SCENE_BOUNDARY,&absent));
    CHECK(absent == 0);
    OK(cosmos_v1_release(ctx,h));
    exact(ctx,gap,6);
    exact(ctx,margin,2);
    exact(ctx,touch,0);
}

static void errors_and_lifetimes(cosmos_context *ctx) {
    const cosmos_handle first = rect(ctx,0,0,1,1);
    cosmos_scene_object items[] = {{1,first},{1,first}};
    cosmos_handle out = 91;
    STATUS(cosmos_v1_query_scene(ctx,items,2,NULL,0,0,&out),COSMOS_BAD_ARGUMENT);
    CHECK(out == 91);
    items[1].id = 9;
    const cosmos_scene_rule bad = {0,1,COSMOS_SCENE_DISJOINT,0,1};
    STATUS(cosmos_v1_query_scene(ctx,items,2,&bad,1,0,&out),COSMOS_BAD_ARGUMENT);
    CHECK(out == 91);
    cosmos_handle h;
    OK(cosmos_v1_query_scene(ctx,items,2,NULL,0,0,&h));
    cosmos_scene_pair pair;
    OK(cosmos_v1_scene_pair(ctx,h,0,&pair));
    CHECK(pair.relation.same_set && pair.distance_order == COSMOS_SCENE_EQUAL);
    STATUS(cosmos_v1_scene_witness(ctx,first,0,0,&out),COSMOS_BAD_HANDLE);
    STATUS(cosmos_v1_scene_witness(ctx,h,1,0,&out),COSMOS_RANGE);
    CHECK(out == 91);
    cosmos_cancel *source;
    OK(cosmos_v1_cancel_open(&source));
    OK(cosmos_v1_set_cancel(ctx,source));
    OK(cosmos_v1_cancel_request(source));
    STATUS(cosmos_v1_scene_witness(ctx,h,0,0,&out),COSMOS_CANCELLED);
    STATUS(cosmos_v1_query_scene(ctx,items,2,NULL,0,0,&out),COSMOS_CANCELLED);
    CHECK(out == 91);
    OK(cosmos_v1_scene_pair(ctx,h,0,&pair));
    CHECK(pair.ids[1] == 9);
    OK(cosmos_v1_set_cancel(ctx,NULL));
    OK(cosmos_v1_cancel_close(source));
    OK(cosmos_v1_release(ctx,h));
    OK(cosmos_v1_release(ctx,first));
    OK(cosmos_v1_query_scene(ctx,NULL,0,NULL,0,0,&h));
    cosmos_scene_info info;
    OK(cosmos_v1_scene_info(ctx,h,&info));
    CHECK(info.objects == 0 && info.pairs == 0 && info.conflicts == 0);
    OK(cosmos_v1_release(ctx,h));
}

int main(void) {
    cosmos_context *ctx;
    OK(cosmos_v1_open(&ctx));
    board(ctx);
    errors_and_lifetimes(ctx);
    OK(cosmos_v1_close(ctx));
    puts("静态场景通过，5 件材料、7 对关系、15 条冲突，孔内净距 6 nm，包覆余量 2 nm，相切距离 0 nm。");
    return 0;
}
