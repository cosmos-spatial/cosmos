extern crate std;
use cosmos_foundation::{CancellationState,CancellationToken};
use cosmos_index::U64KeySource;
use super::{driver::{self,Kind},host};

#[test]
fn complete_real_round_trip_empty_single_equal_and_257_nodes() {
    let cases=[std::vec![],std::vec![0],std::vec![u64::MAX],std::vec![23,23],
        (0..129u64).map(|i|if i%2==0 {u64::MAX-i} else {23}).collect()];
    for keys in cases {
        let state=CancellationState::new();
        let outcome=host::tree_round_trip::<Kind>(&keys,0,state.token()).unwrap();
        let n=keys.len() as u64;
        assert_eq!(outcome.0,Ok((if n==0 {0} else {2*n-1},n)));
        driver::sealed(outcome.1);
        let (l,x8)=driver::layouts(n);
        assert_eq!(outcome.1.borrowed,8*n);
        assert_eq!(outcome.1.exit,driver::control());
        assert_eq!(outcome.1.high_water,outcome.1.limit);
        assert_eq!(outcome.1.limit,8*n+driver::control()+l.allocation_layout().allocation_bytes()+x8.allocation_bytes());
        std::println!("完整宿主n={n} counts={:?} snapshot={:?}",outcome.0,outcome.1);
    }
}

#[test]
fn independent_unbalanced_checked_uses_same_full_scanner() {
    let keys=[0,u64::MAX,23,23];
    // 独立手列不平衡树，左右孩子号大小交错，叶序不是原始输入序。
    let words=[4,3,5,2,0,3,1, 1,2,6,0,0,0,0];
    let source=U64KeySource::<Kind>::new(&keys).unwrap();
    let ledger=driver::ledger(&keys,&words,0);
    let token=CancellationToken::empty();
    let checked=driver::manual_checked(&source,&ledger,&words,token);
    assert_eq!(host::consume_checked(&source,&keys,checked,token),Ok((7,4)));
    driver::released(ledger.snapshot());
    ledger.seal().unwrap();
    driver::sealed(ledger.snapshot());
}
