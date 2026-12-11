use core::cmp::Ordering::{Equal, Greater, Less};

use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode};
use cosmos_manufacturing::{GridPosition, ManufacturingGrid, grid_location_capacity, locate_grid_coordinate, relative_lattice_circle_centers,
    relative_lattice_circle_centers_from_endpoints};
use cosmos_numeric::{QuadraticBranch, QuadraticRef, create_rational_from_i128, rational_square_capacity};

const TOKEN: CancellationToken<'static> = CancellationToken::empty();

#[test]
fn explicit_origin_step_and_closed_encoding_return_exact_brackets() {
    let origin = create_rational_from_i128(1, 3).unwrap();
    let step = create_rational_from_i128(2, 3).unwrap();
    let (origin, step) = (origin.as_ref(TOKEN).unwrap(), step.as_ref(TOKEN).unwrap());
    let grid = ManufacturingGrid::new(&origin, &step, [-2, 3]).unwrap();
    let plan = grid_location_capacity(8).unwrap();
    let mut work = vec![71; plan.workspace_layout().capacity()];
    let interval = |half| GridPosition::Between { lower: -1, upper: 0, half };
    for (n, d, expected) in [
        (-2, 1, GridPosition::BelowRange),
        (-1, 1, GridPosition::Exact(-2)),
        (-1, 6, interval(Less)),
        (0, 1, interval(Equal)),
        (1, 6, interval(Greater)),
        (7, 3, GridPosition::Exact(3)),
        (8, 3, GridPosition::AboveRange),
    ] {
        let value = create_rational_from_i128(n, d).unwrap();
        let value = value.as_ref(TOKEN).unwrap();
        let position = locate_grid_coordinate(&QuadraticRef::rational(&value), &grid, &mut work, &plan, TOKEN).unwrap();
        assert_eq!(position, expected);
    }
}

#[test]
fn both_signed_extremes_and_irrational_half_sides_are_exact() {
    let zero = create_rational_from_i128(0, 1).unwrap();
    let one = create_rational_from_i128(1, 1).unwrap();
    let (zero, one) = (zero.as_ref(TOKEN).unwrap(), one.as_ref(TOKEN).unwrap());
    let grid = ManufacturingGrid::new(&zero, &one, [i64::MIN, i64::MAX]).unwrap();
    let plan = grid_location_capacity(65).unwrap();
    let mut work = vec![83; plan.workspace_layout().capacity()];
    for (lower, upper) in [(i64::MIN, i64::MIN + 1), (i64::MAX - 1, i64::MAX)] {
        let middle = create_rational_from_i128(2 * i128::from(lower) + 1, 2).unwrap();
        let middle = middle.as_ref(TOKEN).unwrap();
        let actual = locate_grid_coordinate(&QuadraticRef::rational(&middle), &grid, &mut work, &plan, TOKEN).unwrap();
        assert_eq!(actual, GridPosition::Between { lower, upper, half: Equal });
    }
    for index in [i64::MIN, i64::MAX] {
        let value = create_rational_from_i128(i128::from(index), 1).unwrap();
        let value = value.as_ref(TOKEN).unwrap();
        assert_eq!(locate_grid_coordinate(&QuadraticRef::rational(&value), &grid, &mut work, &plan, TOKEN).unwrap(), GridPosition::Exact(index));
    }
    for (offset, side) in [(-1, Less), (1, Greater)] {
        let value = create_rational_from_i128((1_i128 << 52) + offset, 1_i128 << 54).unwrap();
        let value = value.as_ref(TOKEN).unwrap();
        let (s, r, c) = rational_square_capacity(&value).unwrap();
        for (branch, sign) in [(QuadraticBranch::Positive, true), (QuadraticBranch::Negative, false)] {
            let value = QuadraticRef::irrational(&zero, branch, &value, &mut vec![0; s.limb_capacity()], &mut vec![0; r.limb_capacity()],
                &mut vec![0; c.limb_capacity()], &s, &r, &c, TOKEN).unwrap();
            let (lower, upper, half) = if sign { (0, 1, side) } else { (-1, 0, side.reverse()) };
            assert_eq!(locate_grid_coordinate(&value, &grid, &mut work, &plan, TOKEN).unwrap(), GridPosition::Between { lower, upper, half });
        }
    }
}

#[test]
fn invalid_grid_or_unavailable_work_does_not_forge_a_classification() {
    let zero = create_rational_from_i128(0, 1).unwrap();
    let one = create_rational_from_i128(1, 1).unwrap();
    let (zero, one) = (zero.as_ref(TOKEN).unwrap(), one.as_ref(TOKEN).unwrap());
    assert_eq!(ManufacturingGrid::new(&zero, &zero, [0, 1]).err().unwrap().code, ErrorCode::ContractMismatch);
    assert_eq!(ManufacturingGrid::new(&zero, &one, [1, -1]).err().unwrap().code, ErrorCode::ContractMismatch);
    let one_slot = ManufacturingGrid::new(&zero, &one, [0, 0]).unwrap();
    let plan = grid_location_capacity(1).unwrap();
    let mut work = vec![41; plan.workspace_layout().capacity() - 1];
    let value = QuadraticRef::rational(&zero);
    let state = CancellationState::new();
    state.request_cancel();
    for (token, expected) in [(state.token(), ErrorCode::Cancelled), (TOKEN, ErrorCode::RepresentationCapacityExceeded)] {
        assert_eq!(locate_grid_coordinate(&value, &one_slot, &mut work, &plan, token).err().unwrap().code, expected);
        assert!(work.iter().all(|&word| word == 41));
    }
    work.push(41);
    assert_eq!(locate_grid_coordinate(&value, &one_slot, &mut work, &plan, TOKEN).unwrap(), GridPosition::Exact(0));
    assert_eq!(locate_grid_coordinate(&QuadraticRef::rational(&one), &one_slot, &mut work, &plan, TOKEN).unwrap(), GridPosition::AboveRange);
}

#[test]
fn lattice_center_family_exactly_matches_small_exhaustive_reference_and_full_width_identity() {
    assert_eq!(relative_lattice_circle_centers([0, 0]).err().unwrap().code, ErrorCode::ContractMismatch);
    let distance = |[x, y]: [i128; 2], [u, v]: [i128; 2]| (x-u).unsigned_abs().pow(2) + (y-v).unsigned_abs().pow(2);
    for dx in -3..=3 {
        for dy in -3..=3 {
            if [dx, dy] == [0, 0] { continue; }
            let family = relative_lattice_circle_centers([dx, dy]).unwrap();
            for x in -5..=5 {
                for y in -5..=5 {
                    let in_family = family.is_some_and(|family| {
                        let [u, v] = family.step;
                        let [a, b] = family.base;
                        let t = if u != 0 { (x-a) / u } else { (y-b) / v };
                        [a+t*u, b+t*v] == [x, y]
                    });
                    assert_eq!(in_family, distance([x, y], [0, 0]) == distance([x, y], [i128::from(dx), i128::from(dy)]));
                }
            }
        }
    }
    for d in [[i64::MIN, i64::MIN], [i64::MIN, 0], [i64::MAX, i64::MAX - 2], [i64::MAX, -i64::MAX]] {
        let c = relative_lattice_circle_centers(d).unwrap().unwrap();
        let [dx, dy] = d.map(i128::from);
        assert_eq!(distance(c.base, [0, 0]), distance(c.base, [dx, dy]));
        assert_eq!(c.step[0] * dx + c.step[1] * dy, 0);
    }
    assert!(relative_lattice_circle_centers([i64::MIN, i64::MAX]).unwrap().is_none());
}

#[test]
fn encoded_endpoints_can_have_full_width_even_and_odd_displacements() {
    let even = [[i64::MIN, 0], [i64::MAX - 1, 0]];
    for ([start, end], sign) in [(even, 1), ([even[1], even[0]], -1)] {
        let family = relative_lattice_circle_centers_from_endpoints(start, end).unwrap().unwrap();
        assert_eq!(family.base, [sign * i128::from(i64::MAX), 0]);
        assert_eq!(family.step, [0, sign]);
        assert_eq!(i128::from(start[0]) + family.base[0], -1);
    }
    let odd = [[i64::MIN, i64::MIN], [i64::MAX, i64::MAX - 2]];
    let wide = i128::from(u64::MAX);
    for ([start, end], sign) in [(odd, 1), ([odd[1], odd[0]], -1)] {
        let family = relative_lattice_circle_centers_from_endpoints(start, end).unwrap().unwrap();
        assert_eq!(family.base, [sign, sign * (wide - 1)]);
        assert_eq!(family.step, [-sign * (wide - 2), sign * wide]);
        // 两端到基点的两个坐标差幅值恰好互换，等距判定无需计算大整数平方。
        let [cx, cy] = family.base;
        let [sx, sy] = start.map(i128::from);
        let [ex, ey] = end.map(i128::from);
        assert_eq!([cx.unsigned_abs(), cy.unsigned_abs()], [(ey - sy - cy).unsigned_abs(), (ex - sx - cx).unsigned_abs()]);
    }
    assert!(relative_lattice_circle_centers_from_endpoints([i64::MIN, 0], [i64::MAX, 0]).unwrap().is_none());
    assert_eq!(relative_lattice_circle_centers_from_endpoints(even[0], even[0]).err().unwrap().code, ErrorCode::ContractMismatch);
}
