use crate::ffi::test_context::Opened;
use super::*;
use crate::{status::{BUDGET, OK}, views::{self, scalar}};
use cosmos_api::{
    AlgebraicMetricExpression::*, ClearanceSupport, LineProjectionFrame, Point, RawPoint32, RoundSupport,
    union_round_supports,
};

fn publish(context: &mut Context, x: i32) -> Handle {
    let input = [x,x+40].map(|v| {
        let p = Point::try_from_i32(RawPoint32::new(v,3)).unwrap();
        RoundSupport { support: ClearanceSupport::Point(p), diameter_nm: 4 }
    });
    let source = union_round_supports(&input).unwrap();
    let frame = LineProjectionFrame::from_integers([3,0], [2,1]);
    let image = source.project_onto_line(frame).unwrap();
    assert_eq!(image.interval_count(), 2);
    context.publish_work(Object::AlgebraicProjection(image), 0).unwrap()
}

fn read_node(ctx: &mut Opened, p: Endpoint, i: u32) -> DistanceNode {
    let mut output = DistanceNode { kind: 99, left: 0, right: 0, reserved: 0, coefficient: Scalar::default() };
    // Safety：本线程独占存活的上下文。输出为另一份对齐、独占可写的栈记录。
    let status = unsafe {
        cosmos_v1_algebraic_projection_node(ctx.raw(), p, i, &mut output)
    };
    assert_eq!(status, OK);
    output
}

#[test]
fn coefficient_reads_rebind_each_row_and_endpoint_without_crossing_owners() {
    let mut opened = Opened::new();
    let owner = opened.with(|ctx| publish(ctx,-5));
    let before = opened.with(|ctx| ctx.outer(0,0).unwrap());
    for row in 0..2 {
        for end in 0..2 {
            let p = Endpoint { owner, row, end, reserved: 0 };
            let count = opened.with(|ctx| p.get(ctx).unwrap().1.expression_count());
            let mut seen = 0;
            for i in 0..count {
                let node = read_node(&mut opened, p, i);
                opened.with(|ctx| {
                    let object = ctx.get(owner).unwrap();
                    let Object::AlgebraicProjection(image) = object else { unreachable!() };
                    let item = image.interval(row as usize).unwrap();
                    let scalar = [item.start, item.end][end as usize];
                    let actual = (node.kind, node.left, node.right);
                    let none = u32::MAX;
                    match scalar.expression(i).unwrap() {
                        Rational(q) => {
                            seen += 1;
                            assert_eq!(actual, (0,none,none));
                            let loc = node.coefficient;
                            assert_eq!((loc.owner,loc.row,loc.field), (owner,2*row+u64::from(end),i));
                            let value = views::scalar(object, loc).unwrap();
                            let item = scalar::coefficient(value, 0, 0).unwrap();
                            assert_eq!(item.sign, i32::from(q.sign()));
                            assert_eq!(item.words(), [q.numerator_limbs(), q.denominator_limbs()]);
                            for bad in [Scalar { row: u64::MAX, ..loc }, Scalar { field: count, ..loc }] {
                                assert_eq!(views::scalar(object, bad).err(), Some(RANGE));
                            }
                        }
                        Add(a,b) => assert_eq!(actual, (1,a,b)),
                        Subtract(a,b) => assert_eq!(actual, (2,a,b)),
                        Multiply(a,b) => assert_eq!(actual, (3,a,b)),
                        Sqrt(a) => assert_eq!(actual, (4,a,none)),
                    }
                    if node.kind != 0 {
                        let bad = Scalar { owner, row: 2*row+u64::from(end), field: i, table: ALGEBRAIC_COEFFICIENT };
                        assert_eq!(views::scalar(object, bad).err(), Some(RANGE));
                    }
                });
            }
            assert!(seen > 0);
        }
    }
    opened.with(|ctx| {
        assert_eq!(ctx.outer(0,0).unwrap(),before);
        ctx.release(owner).unwrap();
    });
}

#[test]
fn exact_borrow_union_and_budget_refusal_preserve_registered_images() {
    let mut opened = Opened::new();
    let (p,second,full,charged) = opened.with(|ctx| {
        let baseline = ctx.outer(0,0).unwrap();
        let left = publish(ctx, 0);
        let second = publish(ctx, 1);
        let resident = ctx.outer(0,0).unwrap();
        let p = Endpoint { owner: left, row: 0, end: 0, reserved: 0 };
        for right in [left, second] {
            let q = Endpoint { owner: right, row: 1, end: 1, reserved: 0 };
            let (a,_) = p.get(ctx).unwrap();
            let (b,_) = q.get(ctx).unwrap();
            let outer = ctx.outer(a.borrowed(Some(b)).unwrap(), COMPARE).unwrap();
            let (Object::AlgebraicProjection(x), Object::AlgebraicProjection(y)) = (a,b) else { unreachable!() };
            let (_, cost) = x.compare_gap_nm_with_cost(y, 2, ctx.cancel()).unwrap();
            assert_eq!(outer + cost.borrowed_bytes, resident + COMPARE);
            assert_eq!(compare(ctx, p, Some(q), 0).unwrap(), -1);
        }
        ctx.leave_test_budget(COMPARE);
        let full = ctx.outer(0,0).unwrap();
        (p,second,full,resident-baseline)
    });
    let mut out = 12;
    // Safety：上下文为本线程独占的存活对象，输入按值传递。对齐输出独占可写且与上下文分离。
    let code = unsafe {
        cosmos_v1_algebraic_projection_compare_integer(opened.raw(), p, 1, &mut out)
    };
    assert_eq!((code,out), (BUDGET,12));
    opened.with(|ctx| {
        assert_eq!(compare(ctx,p,Some(p),0).err(), Some(BUDGET));
        assert_eq!(ctx.outer(0,0).unwrap(), full);
        ctx.release(p.owner).unwrap();
        ctx.release(second).unwrap();
        assert_eq!(ctx.outer(0,0).unwrap(), full-charged);
    });
}

#[test]
fn conversion_admits_both_owners_and_never_registers_a_failed_result() {
    let frame = LineProjectionFrame::from_integers([0,0],[1,0]);
    for fail in [true,false] {
        let mut opened = Opened::new();
        let (owner,before,bytes,cost) = opened.with(|ctx| {
            let original = cosmos_api::Region::rectangle([0,0],[7,3]).unwrap().project_onto_line(frame).unwrap();
            let (_,cost) = original.to_algebraic_with_cost(ctx.cancel()).unwrap();
            let bytes = original.allocation_bytes();
            let owner = ctx.publish_work(Object::Projection(original),0).unwrap();
            if fail { ctx.leave_test_budget(TRANSFER); }
            let before = ctx.outer(0,0).unwrap();
            let obj = ctx.get(owner).unwrap();
            assert_eq!(obj.borrowed(None).unwrap(),cost.borrowed_bytes);
            (owner,before,bytes,cost)
        });
        let mut output = 55;
        // Safety：测试线程独占本地有效上下文。对齐的输出句柄位于独立栈存储。
        let status = unsafe {
            cosmos_v1_projection_to_algebraic(opened.raw(),owner,&mut output)
        };
        opened.with(|ctx| {
            if fail {
                assert_eq!((status,output),(BUDGET,55));
            } else {
                assert_eq!(status,OK);
                assert_eq!(ctx.outer(0,0).unwrap(),before+cost.result_allocation_bytes);
                ctx.release(output).unwrap();
            }
            assert_eq!(ctx.outer(0,0).unwrap(),before);
            ctx.release(owner).unwrap();
            assert_eq!(ctx.outer(0,0).unwrap(),before-bytes);
        });
    }
}
