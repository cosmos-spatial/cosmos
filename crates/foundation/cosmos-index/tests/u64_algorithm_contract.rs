use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode, Result};
use cosmos_index::{U64KeySource, group_offsets, prefix_offsets, stable_sort};
use cosmos_memory::{BufferLayout, OwnedBuffer};

fn fail<T>(value: Result<T>, code: ErrorCode) {
    match value {
        Err(error) => { assert_eq!(error.code, code); assert_eq!(error.stage, None); assert_eq!(error.input_index, None); }
        Ok(_) => panic!("预期{code:?}"),
    }
}

#[test]
fn stable_order_groups_queries_and_independent_relational_oracle() {
    for keys in [&[3,1,3,2,1][..], &[7,7,7,7,7], &[], &[u64::MAX], &[u64::MAX,0,u64::MAX,0], &[4,3,2,1,0]] {
        let source = U64KeySource::<u8>::new(keys).unwrap();
        let layout = BufferLayout::for_capacity(keys.len() as u64).unwrap();
        let mut p_owner = OwnedBuffer::try_allocate(layout).unwrap();
        let mut q_owner = OwnedBuffer::try_allocate(layout).unwrap();
        let mut output = OwnedBuffer::try_allocate(BufferLayout::for_capacity(keys.len() as u64 + 1).unwrap()).unwrap();
        let mut p = p_owner.loan(); let mut q = q_owner.loan(); let mut out = output.loan();
        let sorted = stable_sort(&source, &mut p, &mut q, CancellationToken::empty()).unwrap();
        assert_eq!(sorted.len(), keys.len() as u64);
        // 按每项的严格前驱数独立求秩，不使用排序或归并构造expected。
        for (i, key) in keys.iter().enumerate() {
            let rank = keys.iter().enumerate().filter(|(j, other)| **other < *key || (**other == *key && *j < i)).count();
            let position = sorted.source_at(rank as u64).unwrap();
            assert_eq!(source.resolve(position).unwrap(), i as u64);
            assert_eq!(source.read(position).unwrap(), *key);
        }
        fail(sorted.source_at(keys.len() as u64), ErrorCode::InternalInvariantViolation);
        let groups = group_offsets(&sorted, &mut out, CancellationToken::empty()).unwrap();
        assert_eq!(groups.first(), Some(&0));
        assert_eq!(groups.last(), Some(&(keys.len() as u64)));
        for pair in groups.windows(2) {
            assert!(pair[0] < pair[1]);
            let first = source.read(sorted.source_at(pair[0]).unwrap()).unwrap();
            for rank in pair[0]..pair[1] { assert_eq!(source.read(sorted.source_at(rank).unwrap()).unwrap(), first); }
            if pair[1] < sorted.len() { assert_ne!(source.read(sorted.source_at(pair[1]).unwrap()).unwrap(), first); }
        }
        for key in [0,1,3,4,u64::MAX] {
            let lower = keys.iter().filter(|&&v| v < key).count() as u64;
            let upper = keys.iter().filter(|&&v| v <= key).count() as u64;
            assert_eq!(sorted.lower_bound(key, CancellationToken::empty()).unwrap(), lower);
            assert_eq!(sorted.upper_bound(key, CancellationToken::empty()).unwrap(), upper);
            assert_eq!(sorted.equal_range(key, CancellationToken::empty()).unwrap(), lower..upper);
        }
        if keys == [3,1,3,2,1] { assert_eq!(groups, &[0,2,3,5]); }
        if keys.is_empty() {
            let state = CancellationState::new(); state.request_cancel();
            fail(sorted.lower_bound(0,state.token()), ErrorCode::Cancelled);
            fail(sorted.upper_bound(0,state.token()), ErrorCode::Cancelled);
            fail(sorted.equal_range(0,state.token()), ErrorCode::Cancelled);
        }
    }
}

#[test]
fn source_identity_capacity_preservation_and_cancel_priority() {
    let keys = [3,1,2];
    let source = U64KeySource::<u8>::new(&keys).unwrap();
    let other = U64KeySource::<u8>::new(&keys).unwrap();
    fail(other.read(source.position(0).unwrap()), ErrorCode::ContractMismatch);
    fail(other.resolve(source.position(0).unwrap()), ErrorCode::ContractMismatch);
    let mut p_owner = OwnedBuffer::try_allocate(BufferLayout::for_capacity(3).unwrap()).unwrap();
    let mut q_owner = OwnedBuffer::try_allocate(BufferLayout::for_capacity(2).unwrap()).unwrap();
    let mut p = p_owner.loan(); let mut q = q_owner.loan();
    p.append(44).unwrap(); p.append(55).unwrap(); q.append(66).unwrap();
    fail(stable_sort(&source,&mut p,&mut q,CancellationToken::empty()), ErrorCode::RepresentationCapacityExceeded);
    assert_eq!(p.as_slice(), &[44,55]); assert_eq!(q.as_slice(), &[66]);
    let state = CancellationState::new(); state.request_cancel();
    fail(stable_sort(&source,&mut p,&mut q,state.token()), ErrorCode::Cancelled);
    assert_eq!(p.as_slice(), &[44,55]); assert_eq!(q.as_slice(), &[66]);
    assert_eq!(keys, [3,1,2]);
}

#[test]
fn prefix_exact_zero_max_overflow_and_preflight_preservation() {
    let mut owner = OwnedBuffer::try_allocate(BufferLayout::for_capacity(4).unwrap()).unwrap();
    let mut out = owner.loan();
    assert_eq!(prefix_offsets(&[2,0,3],&mut out,CancellationToken::empty()).unwrap(), &[0,2,2,5]);
    assert_eq!(prefix_offsets(&[u64::MAX],&mut out,CancellationToken::empty()).unwrap(), &[0,u64::MAX]);
    fail(prefix_offsets(&[u64::MAX,1],&mut out,CancellationToken::empty()), ErrorCode::RepresentationCapacityExceeded);
    assert_eq!(out.as_slice(), &[0,u64::MAX]);
    assert_eq!(prefix_offsets(&[],&mut out,CancellationToken::empty()).unwrap(), &[0]);
    out.append(99).unwrap();
    fail(prefix_offsets(&[1,2,3,4],&mut out,CancellationToken::empty()), ErrorCode::RepresentationCapacityExceeded);
    assert_eq!(out.as_slice(), &[0,99]);
    let state = CancellationState::new(); state.request_cancel();
    fail(prefix_offsets(&[1,2,3,4],&mut out,state.token()), ErrorCode::Cancelled);
    assert_eq!(out.as_slice(), &[0,99]);
}
