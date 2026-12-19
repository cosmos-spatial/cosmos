#![forbid(unsafe_code)]

#[path = "algebraic_projection/compact.rs"]
mod compact;
#[path = "algebraic_projection/length.rs"]
mod length;
#[path = "algebraic_projection/lift.rs"]
mod lift;
#[path = "algebraic_projection/parts.rs"]
mod parts;
#[path = "algebraic_projection/gap.rs"]
mod gap;
#[path = "algebraic_projection/reframe.rs"]
mod reframe;
#[path = "algebraic_projection/sets.rs"]
mod sets;

use cosmos_api::{AlgebraicMetricExpression, CancellationState, CancellationToken, ErrorCode, ErrorStage,
    IntegerSign, ProjectionRational};
use core::cmp::Ordering::{Equal, Greater, Less};
use cosmos_api::{
    AlgebraicRegion, ClearanceSupport, LineProjectionFrame as Frame, Point, RawPoint32, Region,
    RoundSupport, union_round_supports,
};

fn p(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x,y)).unwrap() }

fn cap() -> AlgebraicRegion {
    // 圆周半径为 √8，向两侧各扩 4 nm 得到完整圆盘。水平截线 y=1 截出四次端点。
    let disk = union_round_supports(&[RoundSupport {
        support: ClearanceSupport::Circle { center: p(0,0), through: p(2,2) }, diameter_nm: 8,
    }]).unwrap();
    AlgebraicRegion::intersect((&disk, &Region::rectangle([-10,1], [10,10]).unwrap())).unwrap()
}

#[test]
fn clipped_disk_keeps_both_quartic_ends_without_the_source() {
    let image = cap().project_onto_line(Frame::from_integers([0,0],[1,0]))
        .expect("代数圆盘截片应保留两个四次端点");
    assert_eq!(image.interval_count(), 1);
    assert!(!image.interval(0).unwrap().is_point);
}

fn rational<'a>(n: &'a [u32], d: &'a [u32]) -> ProjectionRational<'a> {
    let sign = if n.is_empty() { IntegerSign::Zero } else { IntegerSign::Positive };
    ProjectionRational { sign, numerator: n, denominator: d }
}

fn disks(centers: &[(i32,i32)], diameter_nm: u32) -> AlgebraicRegion {
    let batch: Vec<_> = centers.iter().map(|&(x,y)| RoundSupport {
        support: ClearanceSupport::Point(p(x,y)), diameter_nm,
    }).collect();
    union_round_supports(&batch).unwrap()
}

#[test]
fn exact_integer_bounds_and_local_expression_nodes_cover_a_quartic_parameter() {
    let image = {
        let limbs = [1_000_000u32];
        let zero = rational(&[], &[1]);
        let frame = Frame::from_limbs([zero; 2], [rational(&[1], &limbs), zero]);
        cap().project_onto_line(frame).unwrap()
    };
    assert_eq!(image.frame().unwrap().direction[0].denominator_limbs(), &[1_000_000]);
    let row = image.extent().unwrap();
    // x=10^6 √(23+16√2)。正支上比较 (n²−23·10^12)² 与 512·10^24。
    let compare = |n: u128| {
        let a = n*n - 23*10u128.pow(12);
        (a*a).cmp(&(512*10u128.pow(24)))
    };
    assert_eq!((compare(6_754_806), compare(6_754_807)), (Less, Greater));
    assert_eq!(row.end.compare_integer(6_754_806).unwrap(), Greater);
    assert_eq!(row.end.compare_integer(6_754_807).unwrap(), Less);
    assert_eq!(row.start.compare_integer(-6_754_807).unwrap(), Greater);
    assert_eq!(row.start.compare_integer(-6_754_806).unwrap(), Less);
    let same = cap().project_onto_line(image.frame().unwrap().as_frame()).unwrap();
    assert_eq!(row.start.compare(same.interval(0).unwrap().start).unwrap(), Equal);
    for endpoint in [row.start, row.end] {
        let count = endpoint.expression_count();
        assert!(endpoint.expression_roots().iter().all(|&id| id < count));
        let mut roots = 0;
        for id in 0..count {
            use AlgebraicMetricExpression::*;
            match endpoint.expression(id).unwrap() {
                Rational(q) => assert!(!q.denominator_limbs().is_empty()),
                Add(a,b) | Subtract(a,b) | Multiply(a,b) => assert!(a < id && b < id),
                Sqrt(r) => { assert!(r < id); roots += 1; }
            }
        }
        assert!(roots >= 2);
        assert!(endpoint.expression(count).is_none());
    }
}

#[test]
fn stationary_directions_merge_touching_intervals_and_keep_a_gap() {
    // 三个半径 5 的圆盘在 (3,4) 上的参数中心为 0、2、104/25，半宽均为 1。
    let region = disks(&[(0,0),(14,2),(28,5)], 10);
    let (img,cost) = region.project_onto_line_with_cost(
        Frame::from_integers([0,0],[3,4]), CancellationToken::empty(),
    ).unwrap();
    assert_eq!(cost.projected_edge_count, region.boundary_piece_count());
    assert_eq!(cost.result_allocation_bytes, img.allocation_bytes());
    assert_eq!((img.interval_count(),img.gap_count()), (2,1));
    let first = img.interval(0).unwrap();
    assert_eq!(first.start.compare_integer(-1).unwrap(), Equal);
    assert_eq!(first.end.compare_integer(3).unwrap(), Equal);
    let gap = img.gap(0).unwrap();
    assert_eq!(gap.start.compare(first.end).unwrap(), Equal);
    assert_eq!(gap.end.compare_integer(3).unwrap(), Greater);
    assert_eq!(gap.end.compare_integer(4).unwrap(), Less);
    assert_eq!(gap.end.compare(img.interval(1).unwrap().start).unwrap(), Equal);
    assert_eq!(img.extent().unwrap().end.compare_integer(5).unwrap(), Greater);
    assert!(img.gap(1).is_none() && img.interval(usize::MAX).is_none());
    let reversed = region.project_onto_line(Frame::from_integers([3,4],[-3,-4])).unwrap();
    let last = reversed.interval(1).unwrap();
    assert_eq!(last.start.compare_integer(-2).unwrap(), Equal);
    assert_eq!(last.end.compare_integer(2).unwrap(), Equal);
}

#[test]
fn changing_only_a_tiny_direction_bit_opens_a_real_gap() {
    let region = disks(&[(0,0),(2,4)],2);
    let zero = rational(&[], &[1]);
    let one = rational(&[1], &[1]);
    let tilt = rational(&[1], &[0,0,0,16]);
    for (y, count) in [(zero,1), (tilt,2), (ProjectionRational { sign: IntegerSign::Negative, ..tilt },1)] {
        // e=2^-100。中心间距与直径的正负差取决于 (2+4e)²−4(1+e²)=16e+12e²。
        let image = region.project_onto_line(Frame::from_limbs([zero; 2],[one,y])).unwrap();
        assert_eq!(image.interval_count(), count);
        if count == 2 {
            let gap = image.gap(0).unwrap();
            assert_eq!(gap.start.compare(gap.end).unwrap(), Less);
        }
    }
}

#[test]
fn empty_geometry_does_not_hide_an_invalid_frame_or_cancellation() {
    let empty = disks(&[],2);
    let frame = Frame::from_integers([-9,3],[2,0]);
    let image = empty.project_onto_line(frame).unwrap();
    assert!(image.is_empty() && image.extent().is_none() && image.gap(0).is_none());
    assert_eq!(image.frame().unwrap().origin[0].sign(), -1);
    let zero = rational(&[], &[1]);
    let invalid = Frame::from_limbs([zero;2],[rational(&[6], &[4]),zero]);
    for f in [Frame::from_integers([0;2],[0;2]),invalid] {
        let err = empty.project_onto_line(f).err().unwrap();
        assert_eq!((err.code,err.stage), (ErrorCode::ContractMismatch,Some(ErrorStage::InputValidation)));
    }
    let cancel = CancellationState::new();
    cancel.request_cancel();
    let err = empty.project_onto_line_with_cancel(invalid,cancel.token()).err().unwrap();
    assert_eq!((err.code,err.stage), (ErrorCode::Cancelled,Some(ErrorStage::InputValidation)));
    let other = cap().project_onto_line(frame).unwrap();
    let row = other.interval(0).unwrap();
    assert_eq!(row.start.compare_with_cancel(row.end, cancel.token()).unwrap_err().code, ErrorCode::Cancelled);
}

#[test]
fn compact_slopes_and_clockwise_holes_retain_the_material_image() {
    let triangle = AlgebraicRegion::offset_convex_polygon(&[p(0,0),p(4,0),p(4,4)],1).unwrap();
    let ring = union_round_supports(&[RoundSupport {
        support: ClearanceSupport::Circle { center: p(0,0), through: p(3,4) }, diameter_nm: 4,
    }]).unwrap();
    // 三角形的横坐标范围向两侧各增加 1。圆环孔内的每条水平线仍与闭材料相交。
    for (r,d,left,right) in [(triangle,[1,0],-1,5),(ring,[0,-1],-7,7)] {
        let image = r.project_onto_line(Frame::from_integers([0,0],d)).unwrap();
        assert_eq!(image.interval_count(),1);
        let row = image.interval(0).unwrap();
        assert_eq!(row.start.compare_integer(left).unwrap(),Equal);
        assert_eq!(row.end.compare_integer(right).unwrap(),Equal);
    }
}
