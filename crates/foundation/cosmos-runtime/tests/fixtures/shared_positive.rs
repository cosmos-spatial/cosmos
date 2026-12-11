use cosmos_foundation::CancellationToken;
use cosmos_memory::{BufferLayout,SharedBuffer};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger,shared_result_control_cost,compact_control_cost};

fn create() -> SharedBuffer<u32> {
    let e = shared_result_control_cost::<u32>().unwrap().max(compact_control_cost::<u32>().unwrap());
    let ledger = ResourceLedger::new(0,e,e+128,e+128).unwrap();
    let mut owner = BudgetedBuffer::try_allocate(&ledger,BufferLayout::<u32>::for_capacity(4).unwrap()).unwrap();
    owner.loan().append(11).unwrap(); owner.loan().append(22).unwrap();
    let owner = match owner.try_compact(CancellationToken::empty()) { Ok(owner)=>owner,Err(_)=>panic!("应整理") };
    let frozen = match owner.freeze(2) { Ok(owner)=>owner,Err(_)=>panic!("应封存") };
    let prepared = match frozen.try_prepare_shared() { Ok(value)=>value,Err(_)=>panic!("应准备") };
    assert_eq!(prepared.as_slice(),&[11,22]);
    assert!(!CancellationToken::empty().is_cancelled());
    match prepared.finish_for_return() { Ok(value)=>value,Err(_)=>panic!("应返回") }
}
fn main() {
    fn send_sync<T:Send+Sync+'static>() {}
    send_sync::<SharedBuffer<u32>>();
    let original = create(); let clone = original.try_clone().unwrap();
    assert_eq!(original.as_slice(),&[11,22]);
    std::thread::scope(|scope| { scope.spawn(|| assert_eq!(original.as_slice(),&[11,22])); });
    drop(original);
    std::thread::spawn(move || { assert_eq!(clone.as_slice(),&[11,22]); drop(clone); }).join().unwrap();
}
