use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode, Result};
use cosmos_index::{Domain, U64KeySource, check_permutation, stable_sort};
use cosmos_memory::{BufferLayout, OwnedBuffer};

fn fail<T>(value: Result<T>, expected: ErrorCode) {
    match value {
        Err(error) => { assert_eq!(error.code,expected); assert_eq!(error.stage,None); assert_eq!(error.input_index,None); }
        Ok(_) => panic!("预期拒绝{expected:?}"),
    }
}

#[test]
fn exact_bijections_and_independent_inverse_search() {
    for order in [&[][..],&[0],&[0,1,2,3],&[2,0,3,1],&[1,4,3,0,2]] {
        let old = Domain::<u8>::new(order.len() as u64);
        let new = Domain::<u8>::new(order.len() as u64);
        let mut inverse_owner = OwnedBuffer::try_allocate(BufferLayout::for_capacity(old.len()).unwrap()).unwrap();
        let mut marks_owner = OwnedBuffer::try_allocate(BufferLayout::for_capacity(old.len()/8+u64::from(old.len()%8!=0)).unwrap()).unwrap();
        let mut inverse = inverse_owner.loan();
        let view = check_permutation(&old,&new,order,&mut inverse,marks_owner.loan(),CancellationToken::empty()).unwrap();
        assert_eq!(view.len(),old.len());
        for (j,&i) in order.iter().enumerate() {
            assert_eq!(old.resolve(view.to_old(new.position(j as u64).unwrap()).unwrap()).unwrap(),i);
        }
        // 逐旧位置寻找唯一原像；不调用生产检查/逆表生成expected。
        for i in 0..old.len() {
            let mut found = None;
            for (j,&candidate) in order.iter().enumerate() {
                if candidate == i { assert!(found.is_none()); found = Some(j as u64); }
            }
            assert_eq!(view.to_new(old.position(i).unwrap()).unwrap().index(),found.unwrap());
        }
        if order == [2,0,3,1] {
            let expected = [1,3,0,2];
            for i in 0..4 { assert_eq!(view.to_new(old.position(i).unwrap()).unwrap().index(),expected[i as usize]); }
        }
    }
}

#[test]
fn candidate_rejection_and_domain_length_priority_preserve_preflight() {
    let old = Domain::<u8>::new(3);
    let new = Domain::<u8>::new(3);
    let mut inverse_owner = OwnedBuffer::try_allocate(BufferLayout::for_capacity(4).unwrap()).unwrap();
    let mut marks_owner = OwnedBuffer::try_allocate(BufferLayout::for_capacity(1).unwrap()).unwrap();
    let mut inverse = inverse_owner.loan();
    inverse.append(77).unwrap(); marks_owner.loan().append(0xa5).unwrap();
    for order in [&[0,1][..],&[0,1,2,3]] {
        fail(check_permutation(&old,&new,order,&mut inverse,marks_owner.loan(),CancellationToken::empty()),ErrorCode::CandidateRejected);
        assert_eq!(inverse.as_slice(),&[77]); assert_eq!(marks_owner.as_slice(),&[0xa5]);
    }
    for order in [&[0,1,1][..],&[0,1,3],&[0,1,u64::MAX]] {
        fail(check_permutation(&old,&new,order,&mut inverse,marks_owner.loan(),CancellationToken::empty()),ErrorCode::CandidateRejected);
    }
    for (old_n,new_n,order) in [(3,4,&[0,1,2][..]),(4,3,&[0,1,2,3][..])] {
        let old = Domain::<u8>::new(old_n); let new = Domain::<u8>::new(new_n);
        inverse.truncate(0).unwrap(); inverse.append(77).unwrap();
        marks_owner.loan().truncate(0).unwrap(); marks_owner.loan().append(0xa5).unwrap();
        fail(check_permutation(&old,&new,order,&mut inverse,marks_owner.loan(),CancellationToken::empty()),ErrorCode::ContractMismatch);
        assert_eq!(inverse.as_slice(),&[77]); assert_eq!(marks_owner.as_slice(),&[0xa5]);
        let state = CancellationState::new(); state.request_cancel();
        fail(check_permutation(&old,&new,order,&mut inverse,marks_owner.loan(),state.token()),ErrorCode::Cancelled);
        assert_eq!(inverse.as_slice(),&[77]); assert_eq!(marks_owner.as_slice(),&[0xa5]);
    }
}

#[test]
fn inverse_bitmap_capacity_and_entry_cancel_preserve_existing_prefix() {
    let domain = Domain::<u8>::new(3);
    let mut short_inverse_owner = OwnedBuffer::try_allocate(BufferLayout::for_capacity(2).unwrap()).unwrap();
    let mut inverse_owner = OwnedBuffer::try_allocate(BufferLayout::for_capacity(3).unwrap()).unwrap();
    let mut marks_owner = OwnedBuffer::try_allocate(BufferLayout::for_capacity(1).unwrap()).unwrap();
    let mut empty_marks_owner = OwnedBuffer::try_allocate(BufferLayout::for_capacity(0).unwrap()).unwrap();
    let mut short_inverse = short_inverse_owner.loan(); short_inverse.append(55).unwrap();
    let mut inverse = inverse_owner.loan(); inverse.append(66).unwrap();
    marks_owner.loan().append(0xa5).unwrap();
    fail(check_permutation(&domain,&domain,&[0,1,2],&mut short_inverse,marks_owner.loan(),CancellationToken::empty()),ErrorCode::RepresentationCapacityExceeded);
    assert_eq!(short_inverse.as_slice(),&[55]); assert_eq!(marks_owner.as_slice(),&[0xa5]);
    fail(check_permutation(&domain,&domain,&[0,1,2],&mut inverse,empty_marks_owner.loan(),CancellationToken::empty()),ErrorCode::RepresentationCapacityExceeded);
    assert_eq!(inverse.as_slice(),&[66]); assert_eq!(empty_marks_owner.len(),0);
    let state = CancellationState::new(); state.request_cancel();
    fail(check_permutation(&domain,&domain,&[0,1,2],&mut inverse,marks_owner.loan(),state.token()),ErrorCode::Cancelled);
    assert_eq!(inverse.as_slice(),&[66]); assert_eq!(marks_owner.as_slice(),&[0xa5]);
    let empty = Domain::<u8>::new(0);
    fail(check_permutation(&empty,&empty,&[],&mut inverse,marks_owner.loan(),state.token()),ErrorCode::Cancelled);
}

#[test]
fn real_sorted_adapter_domain_identity_and_same_domain_automorphism() {
    let keys = [3,1,3,2,1];
    let source = U64KeySource::<u8>::new(&keys).unwrap();
    let new = Domain::<u8>::new(5); let foreign_old = Domain::<u8>::new(5); let foreign_new = Domain::<u8>::new(5);
    let layout = BufferLayout::for_capacity(5).unwrap();
    let mut p_owner = OwnedBuffer::try_allocate(layout).unwrap(); let mut q_owner = OwnedBuffer::try_allocate(layout).unwrap();
    let mut inverse_owner = OwnedBuffer::try_allocate(layout).unwrap();
    let mut marks_owner = OwnedBuffer::try_allocate(BufferLayout::for_capacity(1).unwrap()).unwrap();
    let mut p = p_owner.loan(); let mut q = q_owner.loan(); let mut inverse = inverse_owner.loan();
    let sorted = stable_sort(&source,&mut p,&mut q,CancellationToken::empty()).unwrap();
    let view = sorted.permutation(&new,&mut inverse,marks_owner.loan(),CancellationToken::empty()).unwrap();
    let expected_p = [1,4,3,0,2]; let expected_q = [3,0,4,2,1];
    for j in 0..5 {
        let original = view.to_old(new.position(j).unwrap()).unwrap();
        assert_eq!(source.resolve(original).unwrap(),expected_p[j as usize]);
        assert_eq!(source.read(original).unwrap(),keys[expected_p[j as usize] as usize]);
    }
    for i in 0..5 { assert_eq!(new.resolve(view.to_new(source.position(i).unwrap()).unwrap()).unwrap(),expected_q[i as usize]); }
    fail(view.to_old(foreign_new.position(0).unwrap()),ErrorCode::ContractMismatch);
    fail(view.to_new(foreign_old.position(0).unwrap()),ErrorCode::ContractMismatch);
    let view = check_permutation(&new,&new,&expected_p,&mut inverse,marks_owner.loan(),CancellationToken::empty()).unwrap();
    for i in 0..5 { assert_eq!(view.to_new(new.position(i).unwrap()).unwrap().index(),expected_q[i as usize]); }
    assert_eq!(keys,[3,1,3,2,1]);
}
