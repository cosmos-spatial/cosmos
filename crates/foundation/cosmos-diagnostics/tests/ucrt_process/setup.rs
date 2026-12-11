use core::ffi::{c_int,c_char,c_void};
use super::{fixture_error::FixtureError,import_slots::UcrtFile,linkage::LinkageEvidence,scenario::{Scenario,PREFIX}};
// Safety：SDK cdecl _fileno/_setmode/setvbuf/fwrite 的准确声明；仅测试设置使用。
#[link(name="ucrt",kind="dylib")]
unsafe extern "C" {
    fn _fileno(stream:*mut UcrtFile)->c_int;
    fn _setmode(fd:c_int,mode:c_int)->c_int;
    fn setvbuf(stream:*mut UcrtFile,buffer:*mut c_char,mode:c_int,size:usize)->c_int;
    fn fwrite(buffer:*const c_void,size:usize,count:usize,stream:*mut UcrtFile)->usize;
}

/// # Safety
/// 子进程首次 stderr IO/创建线程之前调用；准确 IAT 和宿主 CRT 保活。
/// 返回后整个进程不改流/fd/模式/buffer/new-mode/handler。缓冲泄漏到 OS
/// 进程回收，避免 CRT 终止期继续使用已释放测试存储；不代表生产清理合同。
pub unsafe fn prepare(scenario:Scenario,evidence:&LinkageEvidence)->Result<(),FixtureError> {
    // Safety：query/iob 来自本次已核证同 UCRT 的准确函数指针。
    if unsafe {(evidence.query)()}!=0{return Err(FixtureError::Setup);}
    // Safety：活 CRT，同 appstate，固定 stderr 索引 2；不解引用结果。
    let stream=unsafe {(evidence.iob)(2)};
    if stream.is_null(){return Err(FixtureError::Setup);}
    // Safety：有效 stderr；只取得 fd，不关闭或替换。
    let fd=unsafe {_fileno(stream)};
    if fd<0{return Err(FixtureError::Setup);}
    // Safety：本子进程首次 stderr IO 之前设置自身 binary 模式，此后不改。
    if unsafe {_setmode(fd,0x8000)} == -1{return Err(FixtureError::Setup);}
    if scenario==Scenario::WritePipe {
        // Safety：_IONBF=4，null/0 无外部缓冲，首次 IO 前设置。
        if unsafe {setvbuf(stream,core::ptr::null_mut(),4,0)}!=0{return Err(FixtureError::Setup);}
    } else {
        let buffer=Box::into_raw(Box::new([0u8;4096]));
        // Safety：整块 4096 字节永久保活到子 exit，无 from_raw/引用/读/销毁。
        if unsafe {setvbuf(stream,buffer.cast(),0,4096)}!=0{return Err(FixtureError::Setup);}
    }
    if scenario==Scenario::Prefix {
        // Safety：同 FILE、已成功全缓冲；宿主前缀只写不刷，父先核文件空。
        if unsafe {fwrite(PREFIX.as_ptr().cast(),1,PREFIX.len(),stream)}!=PREFIX.len(){return Err(FixtureError::Setup);}
    }
    Ok(())
}
