//! 两个受检完整容量分区；派生片无新增Loan或独立释放责任。
use crate::NaturalCapacity;
use cosmos_foundation::{Error, ErrorCode, Result};
/// packed必须精确容纳Qn/Qd；全部长度检查在二分前，失败IIV且保持片。O(1)，无分配/共享写。
pub(crate) fn split_rational_outputs<'o>(
    packed: &'o mut [u32],
    qn_capacity: &NaturalCapacity,
    qd_capacity: &NaturalCapacity,
) -> Result<(&'o mut [u32], &'o mut [u32])> {
    let qn_slots = qn_capacity.limb_capacity();
    let qd_slots = qd_capacity.limb_capacity();
    let actual = packed.len();
    let bad_qn = qn_slots > actual;
    if bad_qn {
        return Err(Error::new(ErrorCode::InternalInvariantViolation));
    }
    let tail = actual - qn_slots;
    let bad_qd = tail != qd_slots;
    if bad_qd {
        return Err(Error::new(ErrorCode::InternalInvariantViolation));
    }
    let split_view = &mut *packed;
    let split = split_view.split_at_mut_checked(qn_slots);
    let pair = match split {
        Some(pair) => pair,
        None => return Err(Error::new(ErrorCode::InternalInvariantViolation)),
    };
    let (qn, qd) = pair;
    let assembled = (qn, qd);
    Ok(assembled)
}
/// packed必须精确容纳G/X/Y/Z；先依次受检相减，再三次受检split，无容量和溢出。O(1)，无分配/共享写。
pub(crate) fn split_rational_workspace<'w>(
    packed: &'w mut [u32],
    g_capacity: &NaturalCapacity,
    scratch_capacity: &NaturalCapacity,
) -> Result<(&'w mut [u32], &'w mut [u32], &'w mut [u32], &'w mut [u32])> {
    let g_slots = g_capacity.limb_capacity();
    let s_slots = scratch_capacity.limb_capacity();
    let actual = packed.len();
    let bad_g = g_slots > actual;
    if bad_g {
        return Err(Error::new(ErrorCode::InternalInvariantViolation));
    }
    let tail_g = actual - g_slots;
    let bad_x = s_slots > tail_g;
    if bad_x {
        return Err(Error::new(ErrorCode::InternalInvariantViolation));
    }
    let tail_x = tail_g - s_slots;
    let bad_y = s_slots > tail_x;
    if bad_y {
        return Err(Error::new(ErrorCode::InternalInvariantViolation));
    }
    let tail_y = tail_x - s_slots;
    let bad_z = tail_y != s_slots;
    if bad_z {
        return Err(Error::new(ErrorCode::InternalInvariantViolation));
    }
    let split_view1 = &mut *packed;
    let split1 = split_view1.split_at_mut_checked(g_slots);
    let pair1 = match split1 {
        Some(pair1) => pair1,
        None => return Err(Error::new(ErrorCode::InternalInvariantViolation)),
    };
    let (g, xyz) = pair1;
    let split_view2 = &mut *xyz;
    let split2 = split_view2.split_at_mut_checked(s_slots);
    let pair2 = match split2 {
        Some(pair2) => pair2,
        None => return Err(Error::new(ErrorCode::InternalInvariantViolation)),
    };
    let (x, yz) = pair2;
    let split_view3 = &mut *yz;
    let split3 = split_view3.split_at_mut_checked(s_slots);
    let pair3 = match split3 {
        Some(pair3) => pair3,
        None => return Err(Error::new(ErrorCode::InternalInvariantViolation)),
    };
    let (y, z) = pair3;
    let assembled = (g, x, y, z);
    Ok(assembled)
}
