use cosmos_foundation::CancellationToken;
use cosmos_numeric::{
    FieldArithmetic, FieldStorage, IntegerSign, RadicalTable, RationalSlot, field_integer,
    same_rational,
};
use core::cmp::Ordering;

const TOKEN: CancellationToken<'static> = CancellationToken::empty();

fn slots<const N: usize>(words: &mut [[[u32; 4]; 2]; N]) -> [RationalSlot<'_>; N] {
    words.each_mut().map(|[n, d]| RationalSlot {
        numerator: n,
        denominator: d,
    })
}

#[test]
fn finite_table_product_reduces_all_roots_and_sign_checks_actual_value() {
    let [one, two, three, six, thirty_six] = [&[1][..], &[2], &[3], &[6], &[36]]
        .map(|n| field_integer(IntegerSign::Positive, n, TOKEN).unwrap());
    let negative = one.negated(TOKEN).unwrap();
    let roots = [&two, &three, &six];
    let mut a = [[[0; 4]; 2]; 8];
    let mut b = [[[0; 4]; 2]; 8];
    let mut c = [[[0; 4]; 2]; 8];
    let mut w = [[[0; 4]; 2]; 6];
    let mut buffer = [0; 136];
    let mut scratch = FieldStorage::from_buffer(&mut buffer, [4; 13], 4).unwrap();
    let mut ops = FieldArithmetic {
        workspace: &mut scratch.arithmetic,
        cancel: TOKEN,
    };
    let mut a = RadicalTable::new(slots(&mut a), 3).unwrap();
    let mut b = RadicalTable::new(slots(&mut b), 3).unwrap();
    let mut c = RadicalTable::new(slots(&mut c), 3).unwrap();
    a.set(7, &one, TOKEN).unwrap();
    b.product(&a, &a, &roots, &mut slots(&mut w), &mut ops)
        .unwrap();
    assert!(same_rational(&b.coefficient(0, TOKEN).unwrap(), &thirty_six, TOKEN).unwrap());
    for mask in 1..8 {
        assert!(matches!(
            b.coefficient(mask, TOKEN).unwrap().numerator().sign(),
            IntegerSign::Zero
        ));
    }
    b.set(
        0,
        &field_integer(IntegerSign::Zero, &[], TOKEN).unwrap(),
        TOKEN,
    )
    .unwrap();
    b.set(3, &one, TOKEN).unwrap();
    b.set(4, &negative, TOKEN).unwrap();
    c.sum(&b, &b, false, &mut slots(&mut w)[0], &mut ops)
        .unwrap();
    assert!(matches!(
        c.coefficient(3, TOKEN).unwrap().numerator().sign(),
        IntegerSign::Positive
    ));
    assert_eq!(
        c.sign(&roots, &mut scratch, TOKEN).unwrap(),
        Ordering::Equal
    );
}
