//! 预期由手列新到旧关系给出，不用生产迁移计算oracle。

use cosmos_foundation::{CancellationState, CancellationToken, Error, ErrorCode};
use cosmos_index::{Domain, U64KeySource, migrate_u64_property};
use cosmos_memory::{BufferLayout, Building, OwnedBuffer};

fn owner<T: cosmos_memory::BufferElement>(count: u64) -> OwnedBuffer<T,Building> {
    OwnedBuffer::try_allocate(BufferLayout::for_capacity(count).unwrap()).unwrap()
}
fn empty() -> CancellationToken<'static> { CancellationToken::empty() }

#[test]
fn exact_non_self_inverse_values_and_inverse_return_without_sorting() {
    let values = [0,7,u64::MAX,11];
    let order = [2,0,3,1];
    let reverse = [1,3,0,2];
    let source = U64KeySource::<u8>::new(&values).unwrap();
    let property = source.scalar_property();
    assert_eq!(property.len(),4);
    for i in 0..4 { assert_eq!(property.read(source.position(i).unwrap()).unwrap(),values[i as usize]); }
    let new = Domain::new(4); let back = Domain::new(4);
    let mut inverse_owner = owner::<u64>(4); let mut marks_owner = owner::<u8>(1);
    let mut target_owner = owner::<u64>(4); let mut back_owner = owner::<u64>(4);
    let mut inverse = inverse_owner.loan(); let mut output = target_owner.loan();
    let map = property.permutation(&new,&order,&mut inverse,marks_owner.loan(),empty()).unwrap();
    let migrated = migrate_u64_property(&property,&new,&map,&mut output,empty()).unwrap();
    let expected = [u64::MAX,0,11,7];
    for i in 0..4 { assert_eq!(migrated.read(new.position(i).unwrap()).unwrap(),expected[i as usize]); }
    let mut reverse_inverse_owner = owner::<u64>(4); let mut reverse_marks_owner = owner::<u8>(1);
    let mut reverse_inverse = reverse_inverse_owner.loan(); let mut back_output = back_owner.loan();
    let reverse_map = migrated.permutation(&back,&reverse,&mut reverse_inverse,reverse_marks_owner.loan(),empty()).unwrap();
    let returned = migrate_u64_property(&migrated,&back,&reverse_map,&mut back_output,empty()).unwrap();
    for i in 0..4 { assert_eq!(returned.read(back.position(i).unwrap()).unwrap(),values[i as usize]); }
    assert_eq!(values,[0,7,u64::MAX,11]); assert_eq!(order,[2,0,3,1]); assert_eq!(reverse,[1,3,0,2]);
}

#[test]
fn empty_singleton_and_same_length_foreign_read() {
    for values in [&[][..],&[u64::MAX][..]] {
        let source = U64KeySource::<u8>::new(values).unwrap();
        let property = source.scalar_property(); let new = Domain::new(property.len());
        let mut inverse_owner = owner::<u64>(property.len()); let mut marks_owner = owner::<u8>(1);
        let mut target_owner = owner::<u64>(property.len());
        let mut inverse = inverse_owner.loan(); let mut output = target_owner.loan();
        let order = if values.is_empty() { &[][..] } else { &[0][..] };
        let map = property.permutation(&new,order,&mut inverse,marks_owner.loan(),empty()).unwrap();
        let target = migrate_u64_property(&property,&new,&map,&mut output,empty()).unwrap();
        assert_eq!(target.len(),values.len() as u64);
        if !values.is_empty() {
            assert_eq!(target.read(new.position(0).unwrap()).unwrap(),u64::MAX);
            assert_eq!(target.read(source.position(0).unwrap()).unwrap_err(),Error::new(ErrorCode::ContractMismatch));
        }
    }
    let source = U64KeySource::<u8>::new(&[7]).unwrap();
    let foreign = U64KeySource::<u8>::new(&[7]).unwrap();
    assert_eq!(source.scalar_property().read(foreign.position(0).unwrap()).unwrap_err(),Error::new(ErrorCode::ContractMismatch));
}

#[test]
fn both_map_domains_empty_identity_and_capacity_prechecks_preserve_output() {
    for n in [0_u64,2] {
        let values = [7,11]; let order = [1,0];
        let source = U64KeySource::<u8>::new(&values[..n as usize]).unwrap();
        let other = U64KeySource::<u8>::new(&values[..n as usize]).unwrap();
        let property = source.scalar_property(); let foreign_property = other.scalar_property();
        let new = Domain::new(n); let wrong_new = Domain::new(n);
        let mut inverse_owner = owner::<u64>(n); let mut marks_owner = owner::<u8>(1);
        let mut target_owner = owner::<u64>(2); let mut inverse = inverse_owner.loan();
        let mut output = target_owner.loan(); output.append(99).unwrap();
        let map = foreign_property.permutation(&new,&order[..n as usize],&mut inverse,marks_owner.loan(),empty()).unwrap();
        assert_eq!(migrate_u64_property(&property,&new,&map,&mut output,empty()).err().unwrap(),Error::new(ErrorCode::ContractMismatch));
        assert_eq!(output.as_slice(),&[99]);
        drop(map);
        let map = property.permutation(&new,&order[..n as usize],&mut inverse,marks_owner.loan(),empty()).unwrap();
        assert_eq!(migrate_u64_property(&property,&wrong_new,&map,&mut output,empty()).err().unwrap(),Error::new(ErrorCode::ContractMismatch));
        assert_eq!(output.as_slice(),&[99]);
        let state = CancellationState::new(); state.request_cancel();
        assert_eq!(migrate_u64_property(&property,&wrong_new,&map,&mut output,state.token()).err().unwrap(),Error::new(ErrorCode::Cancelled));
        assert_eq!(output.as_slice(),&[99]);
    }
    let source = U64KeySource::<u8>::new(&[0,u64::MAX]).unwrap(); let property = source.scalar_property();
    let new = Domain::new(2); let mut inverse_owner = owner::<u64>(2); let mut marks_owner = owner::<u8>(1);
    let mut short_owner = owner::<u64>(1); let mut inverse = inverse_owner.loan(); let mut short = short_owner.loan();
    short.append(55).unwrap();
    let map = property.permutation(&new,&[1,0],&mut inverse,marks_owner.loan(),empty()).unwrap();
    assert_eq!(migrate_u64_property(&property,&new,&map,&mut short,empty()).err().unwrap(),Error::new(ErrorCode::RepresentationCapacityExceeded));
    let state = CancellationState::new(); state.request_cancel();
    assert_eq!(migrate_u64_property(&property,&new,&map,&mut short,state.token()).err().unwrap(),Error::new(ErrorCode::Cancelled));
    assert_eq!(short.as_slice(),&[55]);
}
