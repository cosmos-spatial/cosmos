use super::{CONTROL, Opaque, Row, output, write_rows};
use crate::{
    abi::Handle, context::Context, ffi::{call, work}, object::Object,
    status::{ARGUMENT, HANDLE, INTERNAL, RANGE, Result, Status, kernel},
    views::{ABSENT, Scalar, WIRE_SUBINTERVAL},
};
use cosmos_api::{SourceDirection, WireEdge, WireSource, WireSubinterval, bridge};

#[repr(C)]
pub(crate) struct NetworkInfo {
    counts: [u64; 6],
}

#[repr(C)]
pub(crate) struct WireInfo {
    sources: u64,
    contours: u64,
}

/// Safety：有效独占上下文及一条可写的线集来源与轮廓计数。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_wire_info(ctx: *mut Opaque, owner: Handle, out: *mut WireInfo) -> Status {
    // Safety：有效输出在完整读取线集冻结计数后一次写回。
    unsafe { call(ctx, |context| {
        output(ctx, out)?;
        context.outer(0, CONTROL + size_of::<WireInfo>() as u64)?;
        let Object::Wire(wire) = context.get(owner)? else { return Err(HANDLE); };
        out.write(WireInfo { sources: wire.source_count() as u64, contours: wire.contour_count() as u64 });
        Ok(())
    }) }
}

/// Safety：有效独占上下文及一个可写的网节点出度。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_out_degree(ctx: *mut Opaque, owner: Handle, point: u64, out: *mut u64) -> Status {
    // Safety：同一冻结出弧顺序表提供 O(1) 长度。
    unsafe { call(ctx, |context| {
        output(ctx, out)?;
        context.outer(0, CONTROL + size_of::<u64>() as u64)?;
        let Object::Network(network) = context.get(owner)? else { return Err(HANDLE); };
        let order = network.outgoing(point as usize).ok_or(RANGE)?;
        out.write(order.len() as u64);
        Ok(())
    }) }
}

#[repr(C)]
pub(crate) struct PartInfo {
    face: u64,
    points: u64,
    edges: u64,
    walks: u64,
    components: u64,
}

#[repr(C)]
pub(crate) struct Subinterval {
    coordinates: [Scalar; 4],
    claims: u64,
}

/// @brief 在线集原有规范几何上建立带真面和环序的冻结网络。
/// Safety：有效独占上下文及可写句柄输出。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_network(ctx: *mut Opaque, wire: Handle, out: *mut Handle) -> Status {
    // Safety：验证输入和输出后才发布完整网络。
    unsafe { publish(ctx, out, |context| {
        let input = context.get(wire)?;
        let Object::Wire(wire) = input else { return Err(HANDLE); };
        context.has_room()?;
        bridge::network(wire, context.outer(input.borrowed(None)?, CONTROL)?, context.cancel()).map(Object::Network).map_err(kernel)
    }) }
}

/// Safety：有效独占上下文及可写句柄输出。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_face(ctx: *mut Opaque, net: Handle, face: u64, out: *mut Handle) -> Status {
    // Safety：无界面与非法面号先返回，再计算及移交闭包。
    unsafe { publish(ctx, out, |context| {
        let input = context.get(net)?;
        let Object::Network(net) = input else { return Err(HANDLE); };
        if face == 0 { return Err(ARGUMENT); }
        if face as usize >= net.face_count() { return Err(RANGE); }
        context.has_room()?;
        bridge::face(net, face as usize, context.outer(input.borrowed(None)?, CONTROL)?, context.cancel())
            .map(Object::Region).map_err(kernel)
    }) }
}

macro_rules! network_operation {
    ($name:ident, $kernel:ident, $result:ident) => {
        /// Safety：有效独占上下文及可写句柄输出。
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(ctx: *mut Opaque, net: Handle, out: *mut Handle) -> Status {
            // Safety：只在自持结果完整发布后写入句柄。
            unsafe { publish(ctx, out, |context| {
                let input = context.get(net)?;
                let Object::Network(net) = input else { return Err(HANDLE); };
                context.has_room()?;
                bridge::$kernel(net, context.outer(input.borrowed(None)?, CONTROL)?, context.cancel())
                    .map(Object::$result).map_err(kernel)
            }) }
        }
    };
}

network_operation!(cosmos_v1_polygonize, polygonize, RegionParts);
network_operation!(cosmos_v1_merge_faces, merge_faces, Region);

/// Safety：有效独占上下文及可写句柄输出。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_split(
    ctx: *mut Opaque, material: Handle, splitter: Handle, out: *mut Handle,
) -> Status {
    // Safety：两个输入只读独立借用，完整结果发布后才写。
    unsafe { publish(ctx, out, |context| {
        let input = context.get(material)?;
        let other = context.get(splitter)?;
        let (Object::Region(region), Object::Wire(wire)) = (input, other) else { return Err(HANDLE); };
        context.has_room()?;
        bridge::split(region, wire, context.outer(input.borrowed(Some(other))?, CONTROL)?, context.cancel())
            .map(Object::RegionParts).map_err(kernel)
    }) }
}

/// Safety：有效独占上下文及可写句柄输出。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_part(ctx: *mut Opaque, parts: Handle, index: u64, out: *mut Handle) -> Status {
    // Safety：独立复制本件的规范载荷成功后，父对象仍可使用。
    unsafe { publish(ctx, out, |context| {
        let Object::RegionParts(parts) = context.get(parts)? else { return Err(HANDLE); };
        let item = parts.part(index as usize).ok_or(RANGE)?;
        context.has_room()?;
        bridge::part(parts, index as usize, context.outer(item.extraction_bytes(), CONTROL)?, context.cancel())
            .map(Object::Region).map_err(kernel)
    }) }
}

/// Safety：独占上下文及可写不交叠记录。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_part_info(
    ctx: *mut Opaque, parts: Handle, index: u64, out: *mut PartInfo,
) -> Status {
    // Safety：验证完整目录行，再写一份拓扑摘要。
    unsafe { call(ctx, |context| {
        output(ctx, out)?;
        context.outer(0, CONTROL)?;
        let Object::RegionParts(parts) = context.get(parts)? else { return Err(HANDLE); };
        let item = parts.part(index as usize).ok_or(RANGE)?;
        out.write(PartInfo { face: item.face() as u64, points: item.point_count() as u64, edges: item.edge_count() as u64,
            walks: item.walk_count() as u64, components: item.component_count() as u64 });
        Ok(())
    }) }
}

/// Safety：独占上下文和可写分件数量记录。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_part_count(ctx: *mut Opaque, parts: Handle, out: *mut u64) -> Status {
    // Safety：只在确认完整分件报告后写出原目录长度。
    unsafe { call(ctx, |context| {
        output(ctx, out)?;
        context.outer(0, CONTROL)?;
        let Object::RegionParts(parts) = context.get(parts)? else { return Err(HANDLE); };
        out.write(parts.len() as u64);
        Ok(())
    }) }
}

/// Safety：独占上下文及可写不交叠数量记录。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_network_info(
    ctx: *mut Opaque, net: Handle, out: *mut NetworkInfo,
) -> Status {
    // Safety：仅对已经验证的线网写出稳定目录长度。
    unsafe { call(ctx, |context| {
        output(ctx, out)?;
        context.outer(0, CONTROL)?;
        let Object::Network(net) = context.get(net)? else { return Err(HANDLE); };
        let counts = [net.point_count(), net.edge_count(), net.half_edge_count(),
            net.face_count(), net.source_count(), net.contour_count()].map(|n| n as u64);
        out.write(NetworkInfo { counts });
        Ok(())
    }) }
}

/// Safety：独占上下文及容纳 count 条记录的可写数组。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_network_rows(
    ctx: *mut Opaque, owner: Handle, table: u32, subject: u64, first: u64, count: u32, out: *mut Row,
) -> Status {
    // Safety：选择冻结目录并预验全部行。未成功集齐整批时保持原输出。
    unsafe { call(ctx, |context| {
        let object = context.get(owner)?;
        let subject = subject as usize;
        match table {
            0 => {
                let Object::Network(net) = object else { return Err(HANDLE); };
                write_rows(ctx, context, first, count, net.half_edge_count(), out, |index| {
                    let edge = net.half_edge(index).ok_or(INTERNAL)?;
                    Ok(row(&[edge.edge as u64, edge.endpoints[0] as u64, edge.endpoints[1] as u64,
                        edge.twin as u64, edge.left_next as u64, edge.left_face as u64, edge.right_face as u64,
                        u64::from(matches!(edge.direction, SourceDirection::Reverse))]))
                })
            }
            1 => {
                let Object::Network(net) = object else { return Err(HANDLE); };
                let order = net.outgoing(subject).ok_or(RANGE)?;
                let len = order.len();
                let mut values = order.skip(first as usize);
                write_rows(ctx, context, first, count, len, out, |_| Ok(row(&[values.next().ok_or(INTERNAL)? as u64])))
            }
            2 | 3 => {
                let (edges, sources) = match object {
                    Object::Network(net) => (net.edge_count(), net.source_count()),
                    Object::Wire(wire) => (wire.edge_count(), wire.source_count()),
                    _ => return Err(HANDLE),
                };
                if table == 2 {
                    return write_rows(ctx, context, first, count, sources, out, |index| {
                        let item = source(object, index)?;
                        Ok(row(&[item.contour as u64, item.fragment as u64,
                            u64::from(matches!(item.closure, cosmos_api::ContourClosure::Closed)),
                            item.previous.map_or(ABSENT, |v| v as u64), item.next.map_or(ABSENT, |v| v as u64)]))
                    });
                }
                write_rows(ctx, context, first, count, edges, out, |index| {
                    let item = edge(object, index)?;
                    Ok(row(&[item.endpoints[0] as u64, item.endpoints[1] as u64, item.subinterval_count() as u64]))
                })
            }
            4 => {
                let value = subinterval(object, subject >> 32, subject as u32 as usize)?;
                let sources = value.sources();
                let len = sources.len();
                let mut selected = sources.skip(first as usize);
                write_rows(ctx, context, first, count, len, out, |_| {
                    let (source, direction) = selected.next().ok_or(INTERNAL)?;
                    Ok(row(&[source as u64, u64::from(matches!(direction, SourceDirection::Reverse))]))
                })
            }
            _ => Err(ARGUMENT),
        }
    }) }
}

/// Safety：独占上下文及一条可写子区间记录。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_wire_subinterval(
    ctx: *mut Opaque, owner: Handle, edge: u32, index: u32, out: *mut Subinterval,
) -> Status {
    // Safety：只借原区间，写入可再次核验的按值定位符。
    unsafe { call(ctx, |context| {
        output(ctx, out)?;
        context.outer(0, CONTROL)?;
        let value = subinterval(context.get(owner)?, edge as usize, index as usize)?;
        let row = (u64::from(edge) << 32) | u64::from(index);
        let coordinates = [0, 1, 2, 3].map(|field| Scalar { owner, row, table: WIRE_SUBINTERVAL, field });
        out.write(Subinterval { coordinates, claims: value.sources().len() as u64 });
        Ok(())
    }) }
}

fn source(object: &Object, index: usize) -> Result<WireSource> {
    match object {
        Object::Network(net) => net.source(index),
        Object::Wire(wire) => wire.source(index),
        _ => return Err(HANDLE),
    }.ok_or(RANGE)
}

fn edge(object: &Object, index: usize) -> Result<WireEdge<'_>> {
    match object {
        Object::Network(net) => net.edge(index),
        Object::Wire(wire) => wire.edge(index),
        _ => return Err(HANDLE),
    }.ok_or(RANGE)
}

fn subinterval(object: &Object, edge: usize, index: usize) -> Result<WireSubinterval<'_>> {
    match object {
        Object::Network(net) => net.subinterval(edge, index),
        Object::Wire(wire) => wire.subinterval(edge, index),
        _ => return Err(HANDLE),
    }.ok_or(RANGE)
}

fn row(values: &[u64]) -> Row {
    let mut row = Row { values: [ABSENT; 13] };
    row.values[..values.len()].copy_from_slice(values);
    row
}

/// Safety：有效独占上下文及一份可写不交叠句柄。
unsafe fn publish(
    ctx: *mut Opaque, out: *mut Handle, make: impl FnOnce(&Context) -> Result<Object>,
) -> Status {
    // Safety：验证输出且完成构造和发布后才写。
    unsafe { work(ctx, |context| {
        output(ctx, out)?;
        let result = make(context)?;
        out.write(context.publish_work(result, CONTROL)?);
        Ok(())
    }) }
}
