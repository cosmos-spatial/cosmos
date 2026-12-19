//! 二维闭材料的实际截面。按帧读取和登记规则与代数投影共用一条 C 参数路径。
use super::{
    Handle, LineProjectionFrame, Object, Opaque, Rational, Status,
    bridge, kernel, observed_parameters, work,
};

/// @brief 求 O+t d 位于普通或代数闭材料上的全部 t。结果为自持代数参数集。
/// @complexity E 个真边片和 K 个实事件，O(E+K log(K+1)) 次精确操作，另计位长及消元。
/// # Safety
/// 本 DLL 成功 open 的上下文仍存活且由创建线程独占。四个有理描述和完整幅值表
/// 各在一个分配内、已经初始化、对齐且只读，输出独占可写一个对齐句柄。
/// 三个区间互斥且与上下文及其内部存储分离，前件保持至本次同步调用结束。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_section_on_line(
    ctx: *mut Opaque, owner: Handle, records: *const Rational, words: *const u32,
    count: u32, out: *mut Handle,
) -> Status {
    // Safety：独占和有效区间由调用方保证。复用跨度、控制与容量预检，登记成功后一次写回。
    unsafe {
        work(ctx, |context| {
            observed_parameters(ctx, context, owner, records, words, count, out, |object,[x,y,u,v],outer,cancel| {
                let frame = LineProjectionFrame::from_limbs([x,y],[u,v]);
                bridge::algebraic_projection::section(object.region_ref()?,frame,outer,cancel)
                    .map(Object::AlgebraicProjection).map_err(kernel)
            })
        })
    }
}

#[cfg(test)]
#[test]
fn exhausted_section_leaves_the_registered_region_and_output_untouched() {
    use crate::{ffi::test_context::Opened, status::BUDGET};
    let mut ctx = Opened::new();
    let words = [1u32;5];
    let mut parameters = [Rational {sign:0,numerator_words:0,denominator_words:1};4];
    parameters[2] = Rational {sign:1,numerator_words:1,denominator_words:1};
    let (owner,before) = ctx.with(|live| {
        let region = cosmos_api::Region::rectangle([-5,-4],[4,3]).unwrap();
        let id = live.publish_work(Object::Region(region),0).unwrap();
        live.leave_test_budget(super::PARAMETER_CONTROL + size_of_val(&words) as u64);
        (id,live.outer(0,0).unwrap())
    });
    let mut out = 17;
    // Safety：本线程独占 open 成功的存活上下文，三段栈上存储独立、对齐、初始化，
    // 只读参数和可写输出与内部存储互斥，保持至返回。
    let status = unsafe {
        cosmos_v1_section_on_line(ctx.raw(),owner,parameters.as_ptr(),words.as_ptr(),5,&mut out)
    };
    assert_eq!((status,out),(BUDGET,17));
    ctx.with(|live| {
        assert_eq!(live.outer(0,0).unwrap(),before);
        live.release(owner).unwrap();
    });
}
