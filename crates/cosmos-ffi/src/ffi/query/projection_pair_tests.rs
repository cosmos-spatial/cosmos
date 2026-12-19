use super::{COMPARE, SPAN, closest, compare, inputs};
use crate::{context::Context, object::Object, status::BUDGET};
use cosmos_api::{LineProjectionFrame, Region};

#[test]
fn same_and_distinct_projection_handles_restore_the_exact_context_charge() {
    let mut context = Context::new(0).unwrap();
    let empty = context.outer(0, 0).unwrap();
    let frame = LineProjectionFrame::from_integers([1, 3], [2, 0]);
    let publish = |context: &mut Context, x| {
        let region = Region::rectangle([x, 0], [x + 2, 2]).unwrap();
        let value = region.project_onto_line(frame).unwrap();
        context.publish_work(Object::Projection(value), 0).unwrap()
    };
    let left = publish(&mut context, 0);
    let other = publish(&mut context, 5);
    let resident = context.outer(0, 0).unwrap();
    for right in [left, other] {
        let (Object::Projection(a), Object::Projection(b), outer) = inputs(&context, left, right, COMPARE).unwrap()
            else { panic!("普通投影输入类型错误"); };
        let (_, cost) = a.compare_gap_nm_with_cost(b, 3, context.cancel()).unwrap();
        assert_eq!(outer + cost.borrowed_bytes, resident + COMPARE);
        let (_, cost) = a.closest_span_with_cost(b, context.cancel()).unwrap();
        let (_, _, outer) = inputs(&context, left, right, SPAN).unwrap();
        assert_eq!(outer + cost.borrowed_bytes, resident + SPAN);
        let value = compare(&context, left, right, 3).unwrap();
        assert_eq!(value.has_pair, 1);
        assert_eq!(value.order, if left == right { -1 } else { 0 });
        let result = closest(&mut context, left, right).unwrap();
        assert_eq!(context.outer(0, 0).unwrap(), resident + cost.result_allocation_bytes);
        context.release(result).unwrap();
        assert_eq!(context.outer(0, 0).unwrap(), resident);
    }

    // 固定输出仍放得下，但不足以准入内层查询。不得注册或消费任何对象。
    context.leave_test_budget(COMPARE.max(SPAN));
    let full = context.outer(0, 0).unwrap();
    assert_eq!(compare(&context, left, other, 3).err(), Some(BUDGET));
    assert_eq!(closest(&mut context, left, left), Err(BUDGET));
    assert_eq!(context.outer(0, 0).unwrap(), full);
    context.release(left).unwrap();
    context.release(other).unwrap();
    assert_eq!(context.outer(0, 0).unwrap(), full - (resident - empty));
}
