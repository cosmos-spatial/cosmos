//! 有向经过的范围量测。通用 measure 仍按几何支撑计长。
use super::{Handle, Object, Opaque, QUERY_CONTROL, RANGE, Result, Status, bridge, check_spans, kernel,
    position, size_of, span, work};
use crate::status::{ARGUMENT, HANDLE};
use cosmos_api::{WireLength, WireLengthScope as Scope};
use std::ops::Range;

const CONTROL: u64 = QUERY_CONTROL + size_of::<(
    [Scope; 5], [Range<usize>; 5], [Result<WireLength>; 4], [Result<Object>; 3], [usize; 12], Handle,
)>() as u64;

pub(super) fn selection(mode: u32, component: u64) -> Result<Scope> {
    if mode <= 4 && component != 0 { return Err(ARGUMENT); }
    Ok(match mode {
        0 => Scope::All,
        1 => Scope::Interior,
        2 => Scope::Boundary,
        3 => Scope::Complement,
        4 => Scope::Material,
        5 => Scope::InteriorComponent(position(component)?),
        6 => Scope::ClosedComponent(position(component)?),
        7 => Scope::ComplementComponent(position(component)?),
        _ => return Err(ARGUMENT),
    })
}

/// 按指定行程与材料分量累计解析长度。以实际经过数、来源二分、精度和积分位长计费。
/// 只读自持报告，不补跨来源连接线。量测成功后可独立释放报告。
/// # Safety
/// 创建线程独占本 DLL 存活上下文。输出为单个对齐可写句柄，至返回与上下文、
/// 内部存储及其他访问互斥。任一失败不更改输出。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_measure_wire_visits(
    ctx: *mut Opaque, owner: Handle, first: u64, count: u64, mode: u32, component: u64,
    width_bits: u32, out: *mut Handle,
) -> Status {
    // Safety：核验输出与报告身份。冻结结果整份入槽后才写出句柄。
    unsafe {
        work(ctx, |context| {
            check_spans(ctx, &[span(out, 1)?])?;
            let object = context.get(owner)?;
            let Object::WireVisits(report) = object else { return Err(HANDLE); };
            let scope = selection(mode, component)?;
            let end = first.checked_add(count).ok_or(RANGE)?;
            let rows = position(first)?..position(end)?;
            if rows.end > report.len() { return Err(RANGE); }
            context.has_room()?;
            context.outer(0, CONTROL)?;
            let outer = context.outer(object.borrowed(None)?, CONTROL)?;
            let value = bridge::measure_wire_visits(
                report, rows, scope, width_bits, outer, context.cancel(),
            ).map_err(kernel)?;
            out.write(context.publish_work(Object::WireLength(value), CONTROL)?);
            Ok(())
        })
    }
}
