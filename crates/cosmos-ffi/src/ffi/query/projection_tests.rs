use super::report_outer;
use crate::{
    context::{Context, WORKING_LIMIT}, object::Object, parts::Parts, status::LIMIT,
};
use cosmos_api::{
    CancellationToken, ContourClosure::Open, DirectedContour, DirectedFragment::Segment, ErrorCode,
    LineProjectionFrame, Region, WireSet, bridge, intersect_ordinary,
};

#[test]
fn a_projection_is_charged_once_during_length_measurement_and_remains_after_failure() {
    let mut context = Context::new(0).unwrap();
    let baseline = context.outer(0, 0).unwrap();
    let frame = LineProjectionFrame::from_integers([5, 7], [-3, 2]);
    let region = Region::rectangle([0, 0], [10, 9]).unwrap();
    let image = region.project_onto_line(frame).unwrap();
    let handle = context.publish_work(Object::Projection(image), 0).unwrap();
    let resident = context.outer(0, 0).unwrap();
    let object = context.get(handle).unwrap();
    let outer = context.outer(object.borrowed(None).unwrap(), 0).unwrap();
    let Object::Projection(value) = object else { unreachable!() };
    let token = CancellationToken::empty();
    let (_, cost) = value.measure_length_with_cost(32, token).unwrap();
    assert_eq!(cost.borrowed_bytes + outer, resident);
    let err = bridge::measure_projection(value, 32, WORKING_LIMIT, token).err().unwrap();
    assert_eq!(err.code, ErrorCode::BudgetExceeded);
    assert_eq!(context.outer(0, 0).unwrap(), resident);
    context.release(handle).unwrap();
    assert_eq!(context.outer(0, 0).unwrap(), baseline);
}

#[test]
fn reframe_admits_the_whole_word_table_before_reading_even_an_invalid_sign() {
    use super::{PARAMETER_CONTROL, cosmos_v1_projection_reframe};
    use crate::{abi::Rational, status::{ARGUMENT, BUDGET}};
    let words = [1u32; 5];
    let records = [Rational { sign: 2, numerator_words: 0, denominator_words: 1 }; 4];
    for (short, expected) in [(1, BUDGET), (0, ARGUMENT)] {
        let mut context = Context::new(0).unwrap();
        let frame = LineProjectionFrame::from_integers([0, 0], [1, 0]);
        let image = Region::rectangle([0, 0], [4, 4]).unwrap().project_onto_line(frame).unwrap();
        let h = context.publish_work(Object::Projection(image), 0).unwrap();
        context.leave_test_budget(PARAMETER_CONTROL + size_of_val(&words) as u64 - short);
        let before = context.outer(0, 0).unwrap();
        let mut out = 991;
        // Safety：独占本线程的存活上下文。四条描述与完整字表均已初始化，
        // 首条描述的符号非法，字表还有一个未声明的尾字。两段只读数组与可写输出互斥。
        let status = unsafe {
            cosmos_v1_projection_reframe(
                std::ptr::from_mut(&mut context).cast(), h, records.as_ptr(), words.as_ptr(),
                words.len() as u32, &mut out,
            )
        };
        assert_eq!(status, expected);
        assert_eq!(out, 991);
        assert_eq!(context.outer(0, 0).unwrap(), before);
        context.release(h).unwrap();
    }
}

fn check(context: &mut Context, parts: Parts) {
    let baseline = context.outer(0, 0).unwrap();
    let handle = context.publish_work(Object::Parts(parts), 0).unwrap();
    let resident = context.outer(0, 0).unwrap();
    let object = context.get(handle).unwrap();
    let Object::Parts(report) = object else { unreachable!() };
    let outer = context.outer(object.borrowed(None).unwrap(), 0).unwrap();
    let actual = report_outer(report, outer).unwrap();
    let frame = LineProjectionFrame::from_integers([0, 0], [1, 0]);
    let token = CancellationToken::empty();
    let (cost, err) = match report {
        Parts::RegionIntersection(value) => (
            value.project_onto_line_with_cost(frame, token).unwrap().1,
            bridge::project_ordinary(value, frame, WORKING_LIMIT, token).err().unwrap(),
        ),
        Parts::WireIntersection(value) => (
            value.project_onto_line_with_cost(frame, token).unwrap().1,
            bridge::project_wire_intersection(value, frame, WORKING_LIMIT, token).err().unwrap(),
        ),
        Parts::Inset(_) | Parts::AlgebraicIntersection(_) | Parts::AlgebraicWireIntersection(_) => unreachable!(),
    };
    assert_eq!(cost.borrowed_bytes + actual, resident);
    assert_eq!(err.code, ErrorCode::BudgetExceeded);
    assert_eq!(context.outer(0, 0).unwrap(), resident);
    println!("报告内联差额 {}，下层借用 {}", actual - outer, cost.borrowed_bytes);
    if actual > outer { assert_eq!(report_outer(report, u64::MAX), Err(LIMIT)); }
    context.release(handle).unwrap();
    assert_eq!(context.outer(0, 0).unwrap(), baseline);
}

#[test]
fn resident_shell_plus_published_parts_is_the_whole_context_even_when_admission_fails() {
    let mut context = Context::new(0).unwrap();
    let a = Region::rectangle([0, 0], [9, 9]).unwrap();
    let b = Region::rectangle([9, 0], [12, 8]).unwrap();
    check(&mut context, Parts::RegionIntersection(intersect_ordinary(&a, &b).unwrap()));
    let lines = [
        Segment { start: [3, 4], end: [18, 4] },
        Segment { start: [9, 9], end: [12, 10] },
    ];
    let contours = lines.each_ref().map(|edge| DirectedContour {
        closure: Open, fragments: core::slice::from_ref(edge),
    });
    let wire = WireSet::from_directed_contours(&contours).unwrap();
    let pair = wire.intersect_region_ordinary(&a).unwrap();
    assert_eq!(pair.isolated_points().point_count(), 1);
    assert_eq!(pair.curves().edge_count(), 1);
    check(&mut context, Parts::WireIntersection(pair));
}
