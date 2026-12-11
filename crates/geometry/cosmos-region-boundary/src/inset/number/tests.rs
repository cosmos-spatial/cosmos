use super::*;

#[test]
fn compares_four_related_roots_only_in_true_order() {
    let ledger = ResourceLedger::new(0, 8192, 1_048_576, 1_048_576).unwrap();
    let mut exact = Exact::new(&ledger, CancellationToken::empty()).unwrap();
    let b = Coordinate { constant: 0, weights: [1,-1], roots: [72,18], denominator: 1 };
    for (constant, expected) in [(-1,Ordering::Less),(0,Ordering::Equal),(1,Ordering::Greater)] {
        // √2+√8+√18=√72。四个不同根内数仍相关，异号平方比较须保持真实等号。
        let a = Coordinate { constant, weights: [1,1], roots: [2,8], denominator: 1 };
        assert_eq!(exact.compare(a,b).unwrap(), expected);
    }
    drop(exact);
    ledger.seal().unwrap();
}

#[test]
fn compares_cross_products_wider_than_i128() {
    let ledger = ResourceLedger::new(0, 8192, 1_048_576, 1_048_576).unwrap();
    let mut exact = Exact::new(&ledger, CancellationToken::empty()).unwrap();
    let a = Coordinate { constant: 1i128 << 93, weights: [0; 2], roots: [1; 2], denominator: (1u64 << 62) + 1 };
    let b = Coordinate { denominator: a.denominator + 1, ..a };
    assert_eq!(exact.compare(a,b).unwrap(), Ordering::Greater);
    assert_eq!(exact.compare(b,a).unwrap(), Ordering::Less);
    assert_eq!(exact.compare(a,a).unwrap(), Ordering::Equal);
    drop(exact);
    ledger.seal().unwrap();
}
