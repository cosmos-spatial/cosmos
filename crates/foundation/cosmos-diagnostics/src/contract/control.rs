use cosmos_foundation::{Error,ErrorCode,ErrorStage};
use crate::{StderrOutcome as O, ucrt::{ffi::UcrtFile,write::write_with}};
use super::{call::Call,scripted::ScriptedBackend};

const FULL: [Call;8] = [Call::Query,Call::Get {slot:true},Call::Set {value:37},Call::Iob {index:2},
    Call::Lock {same:true},Call::Write {same:true,buffer:true,size:1,count:2},
    Call::Flush {same:true},Call::Unlock {same:true}];
const SHORT: [Call;8] = [Call::Query,Call::Get {slot:true},Call::Set {value:37},Call::Iob {index:2},
    Call::Lock {same:true},Call::Write {same:true,buffer:true,size:1,count:2},
    Call::Unlock {same:true},Call::Unused];

fn case(config: u8, expected: O, calls: &[Call]) {
    let bytes = *b"x\n";
    let before = bytes;
    let original = Error {code:ErrorCode::CoordinateOutOfRange,stage:Some(ErrorStage::CandidateConstruction),input_index:Some(71)};
    let saved = original;
    let input=if config==11 {&bytes[..0]} else {&bytes[..]};
    let mut anchor = 0u8;
    let fake = (&raw mut anchor).cast::<UcrtFile>();
    let mut api = ScriptedBackend::new(fake,input);
    match config {
        1 => api.mode=1, 2 => api.mode=-1, 3 => api.mode=2,
        4 => api.get_status=1, 5 => api.set_status=1, 6 => api.null_stream=true,
        7 => api.written=0, 8 => api.written=1, 9 => api.written=3,
        10 => api.flush_status=-1, _=>{}
    }
    // Safety：假流只被本地替身比较，锚点和记录全程存活；替身不调用 CRT。
    let result = unsafe { write_with(input,&mut api) };
    assert_eq!(result,expected);
    assert_eq!(&api.calls[..calls.len()],calls);
    assert!(api.calls[calls.len()..].iter().all(|x| *x==Call::Unused));
    assert_eq!(api.count,calls.len());
    assert!(!api.abnormal && !api.held);
    assert_eq!(bytes,before);
    assert_eq!(original,saved);
}

#[test] fn empty_has_no_calls() {
    case(11,O::EmptyRecord,&[]);
}
#[test] fn every_nonzero_mode_stops_at_query() { for config in 1..=3 {case(config,O::ModeRejected,&FULL[..1]);} }
#[test] fn errno_read_failure_stops_before_set() {case(4,O::ErrnoReadFailed,&FULL[..2]);}
#[test] fn thread_state_failure_stops_before_iob() {case(5,O::ThreadStateFailed,&FULL[..3]);}
#[test] fn null_stream_stops_before_lock() {case(6,O::StreamUnavailable,&FULL[..4]);}
#[test] fn zero_write_unlocks_without_flush() {case(7,O::WriteNotComplete,&SHORT[..7]);}
#[test] fn short_write_unlocks_without_flush() {case(8,O::WriteNotComplete,&SHORT[..7]);}
#[test] fn overreported_write_unlocks_without_flush() {case(9,O::WriteNotComplete,&SHORT[..7]);}
#[test] fn full_write_flushes_then_unlocks() {case(0,O::WrittenAndFlushed,&FULL);}
#[test] fn flush_failure_unlocks_once() {case(10,O::FlushFailed,&FULL);}
#[test] fn subsequent_call_repeats_gate_without_cache() {
    let bytes=*b"x\n"; let mut anchor=0u8;
    let before=bytes;
    let original=Error {code:ErrorCode::CoordinateOutOfRange,stage:Some(ErrorStage::CandidateConstruction),input_index:Some(71)};
    let saved=original;
    let mut api=ScriptedBackend::new((&raw mut anchor).cast(),&bytes);
    // Safety：本地固定替身，锚点/记录存活，不调用 CRT。
    assert_eq!(unsafe {write_with(&bytes,&mut api)},O::WrittenAndFlushed);
    assert_eq!(api.calls,FULL); assert!(!api.held && !api.abnormal);
    assert_eq!(bytes,before);assert_eq!(original,saved);
    api.reset_trace(); api.mode=1;
    // Safety：同上；改变替身配置验证下一调用重新查询，而非复用前次流。
    assert_eq!(unsafe {write_with(&bytes,&mut api)},O::ModeRejected);
    assert_eq!(api.calls,[Call::Query,Call::Unused,Call::Unused,Call::Unused,Call::Unused,Call::Unused,Call::Unused,Call::Unused]);
    assert_eq!(api.count,1); assert!(!api.held && !api.abnormal);
    assert_eq!(bytes,before);assert_eq!(original,saved);
}
