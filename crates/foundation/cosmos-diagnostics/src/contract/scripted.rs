use core::ffi::{c_int, c_uint, c_void};
use crate::ucrt::{api::Backend, ffi::UcrtFile};
use super::call::Call;

pub(super) struct ScriptedBackend {
    pub calls: [Call;8],
    pub count: usize,
    pub abnormal: bool,
    pub held: bool,
    pub mode: c_int,
    pub get_status: c_int,
    pub set_status: c_int,
    pub null_stream: bool,
    pub written: usize,
    pub flush_status: c_int,
    expected_stream: *mut UcrtFile,
    expected_buffer: *const c_void,
    expected_len: usize,
}

impl ScriptedBackend {
    pub fn new(stream: *mut UcrtFile, bytes: &[u8]) -> Self {
        Self { calls: [Call::Unused;8], count:0, abnormal:false, held:false,
            mode:0, get_status:0, set_status:0, null_stream:false, written:bytes.len(), flush_status:0,
            expected_stream:stream, expected_buffer:bytes.as_ptr().cast(), expected_len:bytes.len() }
    }
    pub fn reset_trace(&mut self) {
        self.calls = [Call::Unused;8]; self.count = 0; self.abnormal = false;
    }
    fn record(&mut self, call: Call, position: usize) {
        self.abnormal |= self.count != position;
        if self.count < self.calls.len() { self.calls[self.count] = call; }
        else { self.abnormal = true; }
        self.count = self.count.saturating_add(1);
    }
}

// Safety：替身仅同步按值记录，不调用用户代码/CRT，不保收到的指针；预给身份
// 仅比较。get 的 raw 写由 worker 的合法局部槽保证；所有异常只置标志。
unsafe impl Backend for ScriptedBackend {
    unsafe fn query_new_mode(&mut self) -> c_int {
        self.record(Call::Query,0); self.mode
    }
    unsafe fn get_errno(&mut self, value: *mut c_int) -> c_int {
        let slot = !value.is_null();
        self.record(Call::Get {slot},1);
        if !slot { self.abnormal = true; return 1; }
        // Safety：worker 仅传仍活本地 c_int 的 raw 地址，不缓存此地址。
        unsafe { value.write(37) };
        self.get_status
    }
    unsafe fn set_errno(&mut self, value: c_int) -> c_int {
        self.abnormal |= value != 37;
        self.record(Call::Set {value},2); self.set_status
    }
    unsafe fn iob(&mut self, index: c_uint) -> *mut UcrtFile {
        self.abnormal |= index != 2;
        self.record(Call::Iob {index},3);
        if self.null_stream { core::ptr::null_mut() } else { self.expected_stream }
    }
    unsafe fn lock(&mut self, stream: *mut UcrtFile) {
        let same = stream == self.expected_stream;
        self.abnormal |= !same || self.held;
        self.record(Call::Lock {same},4); self.held = true;
    }
    unsafe fn write(&mut self, buffer: *const c_void, size: usize, count: usize, stream: *mut UcrtFile) -> usize {
        let same = stream == self.expected_stream;
        let buffer = buffer == self.expected_buffer;
        self.abnormal |= !same || !buffer || !self.held || size != 1 || count != self.expected_len;
        self.record(Call::Write {same,buffer,size,count},5); self.written
    }
    unsafe fn flush(&mut self, stream: *mut UcrtFile) -> c_int {
        let same = stream == self.expected_stream;
        self.abnormal |= !same || !self.held;
        self.record(Call::Flush {same},6); self.flush_status
    }
    unsafe fn unlock(&mut self, stream: *mut UcrtFile) {
        let same = stream == self.expected_stream;
        self.abnormal |= !same || !self.held || (self.count != 6 && self.count != 7);
        self.record(Call::Unlock {same},self.count); self.held = false;
    }
}
