mod read_support;
use cosmos_foundation::{Error, ErrorCode};
use cosmos_graph_checker::SourceTreeNodeKind;
use cosmos_index::U64KeySource;
use read_support::{driver, host::read_probe, Kind, ReadProbe};

#[test]
fn empty_single_extremes_and_repeated_source_occurrences() {
    let source=U64KeySource::<Kind>::new(&[]).unwrap();
    let ledger=driver::ledger::<Kind>(&[],&[]);
    let checked=driver::checked(&source,&ledger,&[]);
    assert_eq!(checked.node_count(),Ok(0));
    for index in [0,usize::MAX] {
        assert_eq!(checked.node_position(index).err().unwrap(),Error::new(ErrorCode::InternalInvariantViolation));
    }
    drop(checked);ledger.seal().unwrap();
    for key in [0,u64::MAX] {
        let keys=[key];let words=[0,0];let source=U64KeySource::<Kind>::new(&keys).unwrap();
        let ledger=driver::ledger::<Kind>(&keys,&words);let checked=driver::checked(&source,&ledger,&words);
        assert_eq!(checked.node_count(),Ok(1));
        assert_eq!(read_probe(&checked,&source,0),Ok(ReadProbe::Leaf{key}));
        assert_eq!(checked.node_position(usize::MAX).err().unwrap().code,ErrorCode::InternalInvariantViolation);
        drop(checked);ledger.seal().unwrap();
    }
    let keys=[23,23];let words=[1,0,1,2,0,0];let source=U64KeySource::<Kind>::new(&keys).unwrap();
    let ledger=driver::ledger::<Kind>(&keys,&words);let checked=driver::checked(&source,&ledger,&words);
    for (node,expected) in [(1,0),(2,1)] {
        let position=checked.node_position(node).unwrap();
        match checked.read_node(position).unwrap() {
            SourceTreeNodeKind::Leaf{source:position}=>{
                assert_eq!(position.index(),expected);assert_eq!(source.read(position),Ok(23));
            }
            SourceTreeNodeKind::Branch{..}=>panic!("手列叶不得合并"),
        }
    }
    drop(checked);ledger.seal().unwrap();
}

#[test]
fn independent_hand_tree_children_are_readable_in_both_number_orders() {
    let keys=[10,20,30,40];
    // 独立手列：左[4,3,5,2,0,3,1]，右[1,2,6,0,0,0,0]。
    let words=[4,3,5,2,0,3,1,1,2,6,0,0,0,0];
    let source=U64KeySource::<Kind>::new(&keys).unwrap();let ledger=driver::ledger::<Kind>(&keys,&words);
    let checked=driver::checked(&source,&ledger,&words);
    let expected=[ReadProbe::Branch{left:4,right:1},ReadProbe::Branch{left:3,right:2},
        ReadProbe::Branch{left:5,right:6},ReadProbe::Leaf{key:30},ReadProbe::Leaf{key:10},
        ReadProbe::Leaf{key:40},ReadProbe::Leaf{key:20}];
    assert_eq!(checked.node_count(),Ok(7));
    for (node,expected) in expected.into_iter().enumerate() {
        assert_eq!(read_probe(&checked,&source,node),Ok(expected));
        let position=checked.node_position(node).unwrap();
        if let SourceTreeNodeKind::Branch{left,right}=checked.read_node(position).unwrap() {
            assert!(checked.read_node(left).is_ok());assert!(checked.read_node(right).is_ok());
        }
    }
    drop(checked);ledger.seal().unwrap();
}

#[test]
fn real_same_source_equal_payload_checked_identity_and_copy_reuse() {
    let keys=[23,23];let words=[1,0,1,2,0,0];
    let source=U64KeySource::<Kind>::new(&keys).unwrap();
    let a=driver::ledger::<Kind>(&keys,&words);let b=driver::ledger::<Kind>(&keys,&words);
    let first=driver::checked(&source,&a,&words);let second=driver::checked(&source,&b,&words);
    assert!(!core::ptr::eq(&first,&second));
    assert_eq!(first.packed_for(&source).unwrap(),second.packed_for(&source).unwrap());
    let position=first.node_position(1).unwrap();let copied=position;let cloned=position.clone();
    assert_eq!(copied.index(),1);assert_eq!(cloned.index(),1);
    assert!(first.read_node(position).is_ok());assert!(first.read_node(copied).is_ok());assert!(first.read_node(cloned).is_ok());
    assert_eq!(second.read_node(position).err().unwrap(),Error::new(ErrorCode::ContractMismatch));
    assert!(second.read_node(second.node_position(position.index()).unwrap()).is_ok());
    drop(first);drop(second);a.seal().unwrap();b.seal().unwrap();
}

#[test]
fn leaf_source_position_outlives_tree_with_non_static_non_copy_kind() {
    struct Borrowed<'a>{_value:&'a u64}
    fn exercise<'a>(value:&'a u64) {
        let _kind=Borrowed{_value:value};let keys=[*value];let words=[0,0];
        let source=U64KeySource::<Borrowed<'a>>::new(&keys).unwrap();
        let foreign=U64KeySource::<Borrowed<'a>>::new(&keys).unwrap();
        let ledger=driver::ledger::<Borrowed<'a>>(&keys,&words);let checked=driver::checked(&source,&ledger,&words);
        let source_position=match checked.read_node(checked.node_position(0).unwrap()).unwrap() {
            SourceTreeNodeKind::Leaf{source}=>source,
            SourceTreeNodeKind::Branch{..}=>panic!("单叶"),
        };
        assert_eq!(foreign.read(source_position),Err(Error::new(ErrorCode::ContractMismatch)));
        drop(checked);
        assert_eq!(source.read(source_position),Ok(*value));
        ledger.seal().unwrap();
    }
    let value=9;exercise(&value);
}
