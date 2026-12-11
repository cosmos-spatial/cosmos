extern crate std;
use core::alloc::Layout;
use core::mem::size_of;
use core::num::TryFromIntError;
use core::ptr::NonNull;
use core::sync::atomic::{AtomicUsize,Ordering};
use cosmos_foundation::{Error,ErrorCode,Result};
use cosmos_memory::{BufferElement,Frozen,OwnedBuffer,PreparedControl,SharedBuffer,SharedControlLayout,UniqueShared,shared_attach_control_cost,shared_query_control_cost};
use crate::{ResourceLedger,LedgerSnapshot,LiveCharge,PendingCharge,PreparedResult,shared_result_control_cost};
use super::super::{BudgetedBuffer,PendingGuard,ReleaseAfterOwner,two_buffer_control_cost};
use super::super::shared::ReleasePrepared;

#[test]
fn shared_control_matches_independent_u128_full_groups_and_checked_overflow() {
    fn s<T>() -> u128 { size_of::<T>() as u128 }
    fn check<T:BufferElement>() {
        // 私有Memory类型的Cattach/Cquery在Memory测试中以独立u128式核对；
        // 此处只使用两个查询值，完整独立复算Runtime每个分组，不复用sum。
        let attach = shared_attach_control_cost::<T>().unwrap() as u128;
        let prepare = 2*s::<BudgetedBuffer<'_,T,Frozen>>()+2*s::<PreparedResult<'_,T>>()
            +2*s::<ReleasePrepared<'_>>()+3*s::<PreparedControl<T>>()+2*s::<UniqueShared<T>>()
            +3*s::<SharedControlLayout<T>>()+s::<Result<SharedControlLayout<T>>>()+s::<Result<PreparedControl<T>>>()
            +s::<Result<PendingCharge<'_>>>()+s::<core::result::Result<PreparedResult<'_,T>,(Error,BudgetedBuffer<'_,T,Frozen>)>>()
            +2*s::<PendingGuard<'_>>()+2*s::<ReleaseAfterOwner<'_>>()+2*s::<OwnedBuffer<T,Frozen>>()
            +3*s::<Error>()+4*s::<u64>()+3*s::<usize>()+2*s::<Layout>()
            +s::<core::result::Result<u64,TryFromIntError>>()+s::<Option<u64>>()+s::<Result<u64>>()+attach;
        let finish = 2*s::<PreparedResult<'_,T>>()+2*s::<ReleasePrepared<'_>>()
            +s::<core::result::Result<SharedBuffer<T>,(Error,PreparedResult<'_,T>)>>()
            +4*s::<Option<LiveCharge<'_>>>()+2*s::<LiveCharge<'_>>()+2*s::<ResourceLedger>()+s::<LedgerSnapshot>()
            +3*s::<Error>()+6*s::<u64>()+2*s::<&ResourceLedger>()+4*s::<&mut Option<LiveCharge<'_>>>()
            +2*s::<Result<()>>()+2*s::<Option<u64>>()+2*s::<Result<u64>>()
            +2*s::<Option<&LiveCharge<'_>>>()+4*s::<&LiveCharge<'_>>()+2*s::<&Option<LiveCharge<'_>>>()+2*s::<bool>();
        let share = 3*s::<SharedBuffer<T>>()+s::<Result<SharedBuffer<T>>>()+2*s::<UniqueShared<T>>()
            +2*s::<SharedControlLayout<T>>()+2*s::<Layout>()+2*s::<NonNull<()>>()+6*s::<usize>()
            +2*s::<core::result::Result<usize,usize>>()+2*s::<Error>()+2*s::<bool>()+2*s::<Result<bool>>()
            +2*s::<Ordering>()+2*s::<&AtomicUsize>()+2*s::<&mut usize>();
        let query = shared_query_control_cost::<T>().unwrap() as u128+2*s::<&PreparedResult<'_,T>>();
        let e03b = two_buffer_control_cost::<T>().unwrap() as u128;
        assert_eq!(shared_result_control_cost::<T>().unwrap() as u128,e03b+prepare+finish+share+query);
        std::println!("E03B={e03b} Cprepare={prepare} Cfinish={finish} Cshare={share} Cquery={query} E03D={}",e03b+prepare+finish+share+query);
    }
    check::<u8>(); check::<u32>(); check::<u64>();
    assert_eq!(super::sum(&[(2,u64::MAX)]).unwrap_err().code,ErrorCode::RepresentationCapacityExceeded);
    assert_eq!(super::sum(&[(1,u64::MAX),(1,1)]).unwrap_err().code,ErrorCode::RepresentationCapacityExceeded);
}
