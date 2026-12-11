//! 验证专用模块归属与显式字段编码，不解引用函数代码或模块内容。

use core::ffi::{c_int,c_uint,c_void};
use super::{fixture_error::FixtureError,import_slots::{self as slots,UcrtFile,NAMES}};
type HModule=*mut c_void;

// Safety：Windows x64 SDK 准确 system ABI；FROM_ADDRESS 地址不被 Rust 解引用。
#[link(name="kernel32")]
unsafe extern "system" {
    fn GetModuleHandleExW(flags:u32,address:*const u16,module:*mut HModule)->c_int;
    fn GetModuleFileNameW(module:HModule,buffer:*mut u16,capacity:u32)->u32;
}
pub struct ModulePath {data:[u16;32768],len:usize}
pub struct LinkageEvidence {
    pub pid:u32,pub exe:usize,pub ucrt:usize,pub rows:[[usize;3];8],pub path:ModulePath,
    pub query:unsafe extern "C" fn()->c_int,
    pub iob:unsafe extern "C" fn(c_uint)->*mut UcrtFile,
}

/// # Safety
/// address 属于本次保活、无 hook/卸载的模块；只交给 Windows FROM_ADDRESS。
unsafe fn module_for_address(address:*const c_void)->Result<HModule,FixtureError> {
    let mut module=core::ptr::null_mut();
    // Safety：输出是活本地 HMODULE 槽，flags 4|2 不增 refcount，不 FreeLibrary。
    let status=unsafe {GetModuleHandleExW(4|2,address.cast(),&raw mut module)};
    if status==0 || module.is_null(){Err(FixtureError::Linkage)}else{Ok(module)}
}
/// # Safety
/// module 是保活且无卸载的 Windows 模块句柄；输出固定缓冲可写。
unsafe fn module_path(module:HModule)->Result<ModulePath,FixtureError> {
    let mut path=ModulePath {data:[0;32768],len:0};
    // Safety：固定数组容量准确，Windows 写 UTF16 字符，Rust 不解模块。
    let len=unsafe {GetModuleFileNameW(module,path.data.as_mut_ptr(),32768)} as usize;
    if len==0 || len>=32768 || path.data[len]!=0{return Err(FixtureError::Linkage);}
    path.len=len;Ok(path)
}

/// # Safety
/// 实际运行前已通过本配置产物硬门禁：普通 eager 导入，无 delay/static/Debug/
/// _o_/二次 __imp_；IAT 初始化早于 Rust 且以后不变，无 hook 或 unload。
pub unsafe fn capture_imports()->Result<LinkageEvidence,FixtureError> {
    // Safety：每个准确槽只读一次，类型逐项匹配，loader 及保持不变前件见上。
    let (query,get,set,iob,lock,write,flush,unlock)=unsafe {
        (slots::QUERY,slots::GET,slots::SET,slots::IOB,slots::LOCK,slots::WRITE,slots::FLUSH,slots::UNLOCK)
    };
    let addresses=[query as *const c_void,get as *const c_void,set as *const c_void,iob as *const c_void,
        lock as *const c_void,write as *const c_void,flush as *const c_void,unlock as *const c_void];
    let slot_addresses=[(&raw const slots::QUERY).cast::<c_void>(),(&raw const slots::GET).cast(),
        (&raw const slots::SET).cast(),(&raw const slots::IOB).cast(),(&raw const slots::LOCK).cast(),
        (&raw const slots::WRITE).cast(),(&raw const slots::FLUSH).cast(),(&raw const slots::UNLOCK).cast()];
    // Safety：本函数代码及八实际目标/IAT 均由本次已加载且保活的模块提供。
    let exe=unsafe {module_for_address(capture_imports as *const c_void)}?;
    // Safety：query 指针来自准确 eager IAT 槽。
    let ucrt=unsafe {module_for_address(addresses[0])}?;
    let mut rows=[[0;3];8];
    for index in 0..8 {
        // Safety：同一预先核证的槽/函数地址，仅交 FROM_ADDRESS 查询。
        if unsafe {module_for_address(slot_addresses[index])}?!=exe || unsafe {module_for_address(addresses[index])}?!=ucrt {
            return Err(FixtureError::Linkage);
        }
        let slot=slot_addresses[index] as usize;
        rows[index]=[slot,slot.checked_sub(exe as usize).ok_or(FixtureError::Linkage)?,addresses[index] as usize];
    }
    // Safety：ucrt 保活且无卸载；只取得路径，不解模块内容。
    let path=unsafe {module_path(ucrt)}?;
    Ok(LinkageEvidence {pid:std::process::id(),exe:exe as usize,ucrt:ucrt as usize,rows,path,query,iob})
}

pub fn encode(value:&LinkageEvidence)->Vec<u8> {
    let mut bytes=Vec::with_capacity(4+16+8*24+4+value.path.len*2);
    bytes.extend_from_slice(&value.pid.to_le_bytes());bytes.extend_from_slice(&(value.exe as u64).to_le_bytes());
    bytes.extend_from_slice(&(value.ucrt as u64).to_le_bytes());
    for row in value.rows {for entry in row {bytes.extend_from_slice(&(entry as u64).to_le_bytes());}}
    bytes.extend_from_slice(&(value.path.len as u32).to_le_bytes());
    for unit in &value.path.data[..value.path.len] {bytes.extend_from_slice(&unit.to_le_bytes());}
    bytes
}

pub fn check_frame(data:&[u8],pid:u32,gate:&str)->Result<String,FixtureError> {
    if data.len()<216{return Err(FixtureError::Linkage);}
    let number=|offset:usize,width:usize|->Result<u64,FixtureError>{
        let slice=data.get(offset..offset+width).ok_or(FixtureError::Linkage)?;
        let mut bytes=[0;8];bytes[..width].copy_from_slice(slice);Ok(u64::from_le_bytes(bytes))
    };
    if number(0,4)?!=pid as u64{return Err(FixtureError::Linkage);}
    let exe=number(4,8)?;let ucrt=number(12,8)?;if exe==0||ucrt==0{return Err(FixtureError::Linkage);}
    let units=number(212,4)? as usize;
    if units==0||units>=32768||data.len()!=216+2*units{return Err(FixtureError::Linkage);}
    let path=String::from_utf16(&data[216..].chunks_exact(2).map(|x|u16::from_le_bytes([x[0],x[1]])).collect::<Vec<_>>()).map_err(|_|FixtureError::Linkage)?;
    let mut lines=gate.lines();let wanted_path=lines.next().ok_or(FixtureError::Linkage)?;
    if !path.eq_ignore_ascii_case(wanted_path){return Err(FixtureError::Linkage);}
    let mut report=format!("pid={pid} exe={exe:#x} ucrt={ucrt:#x} module={path}\n");
    for (index,name) in NAMES.iter().enumerate() {
        let mut item=lines.next().ok_or(FixtureError::Linkage)?.split('\t');
        if item.next()!=Some(name){return Err(FixtureError::Linkage);}
        let expected=u64::from_str_radix(item.next().ok_or(FixtureError::Linkage)?,16).map_err(|_|FixtureError::Linkage)?;
        if item.next().is_some(){return Err(FixtureError::Linkage);}
        let slot=number(20+24*index,8)?;let rva=number(28+24*index,8)?;let target=number(36+24*index,8)?;
        if rva!=expected||slot.checked_sub(exe)!=Some(rva)||target==0{return Err(FixtureError::Linkage);}
        report.push_str(&format!("{name} slot={slot:#x} rva={rva:#x} target={target:#x}\n"));
    }
    if lines.next().is_some(){return Err(FixtureError::Linkage);}
    Ok(report)
}
