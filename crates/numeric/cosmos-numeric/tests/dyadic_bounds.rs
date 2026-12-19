#![forbid(unsafe_code)]

use cosmos_foundation::{CancellationState, ErrorCode};
use cosmos_numeric::{IntegerSign::{Negative, Positive, Zero}, dyadic::{DyadicContext, dyadic_control_bytes}};
use cosmos_runtime::ResourceLedger;

#[test]
fn same_grid_preserves_signed_wide_limbs_and_rejects_an_invalid_order() {
    let state = CancellationState::new();
    let ledger = ResourceLedger::new(0,dyadic_control_bytes().unwrap(),2_000_000,2_000_000).unwrap();
    {
        let ctx = DyadicContext::new(437,&ledger,state.token());
        let mut wide = [0u32; 15];
        wide[0] = 37;
        wide[14] = 5;
        let mut adjacent = wide;
        adjacent[0] += 1;
        let x = ctx.from_grid_bounds((Negative,&adjacent),(Negative,&wide)).unwrap();
        assert!(matches!((x.lower().0,x.upper().0),(Negative,Negative)));
        assert_eq!(x.lower().1,adjacent);
        assert_eq!(x.upper().1,wide);
        assert!(ctx.within_width(&x,437).unwrap());
        assert!(!ctx.within_width(&x,438).unwrap());
        let y = ctx.from_grid_bounds((Zero,&[]),(Positive,&wide)).unwrap();
        assert!(y.lower().1.is_empty());
        assert_eq!(y.upper().1,wide);
        assert!(ctx.from_grid_bounds((Negative,&wide),(Negative,&adjacent)).is_err());
        for (sign,magnitude) in [(Negative,&[][..]),(Zero,&[1][..]),(Positive,&[1,0][..])] {
            assert!(ctx.from_grid_bounds((Zero,&[]),(sign,magnitude)).is_err());
        }
        state.request_cancel();
        assert_eq!(ctx.from_grid_bounds((Zero,&[]),(Zero,&[])).err().unwrap().code,ErrorCode::Cancelled);
    }
    ledger.seal().unwrap();
    let s = ledger.snapshot();
    assert_eq!((s.used,s.pending),(s.exit,0));
}
