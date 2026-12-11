#![deny(unsafe_op_in_unsafe_fn)]
//! 无库内观察的真实终止进程；平台机制逐项复用已审Diagnostics辅助。
#[path="numeric_creation_terminal/parent.rs"] mod parent;
#[path="numeric_creation_terminal/child.rs"] mod child;
#[path="numeric_creation_terminal/lifecycle.rs"] mod lifecycle;
#[path="../../../foundation/cosmos-diagnostics/tests/ucrt_process/fixture_error.rs"] mod fixture_error;
#[path="../../../foundation/cosmos-diagnostics/tests/ucrt_process/import_slots.rs"] mod import_slots;
#[path="../../../foundation/cosmos-diagnostics/tests/ucrt_process/linkage.rs"] mod linkage;
#[path="../../../foundation/cosmos-diagnostics/tests/ucrt_process/protocol.rs"] mod protocol;
#[path="../../../foundation/cosmos-diagnostics/tests/ucrt_process/protocol_tag.rs"] mod protocol_tag;
#[path="../../../foundation/cosmos-diagnostics/tests/ucrt_process/scenario.rs"] mod scenario;
#[path="../../../foundation/cosmos-diagnostics/tests/ucrt_process/setup.rs"] mod setup;

fn main()->std::process::ExitCode {
    let args=std::env::args().skip(1).collect::<Vec<_>>();
    let result=if args.first().map(String::as_str)==Some("--child") {child::run(&args[1..])} else {parent::run(&args)};
    match result {Ok(())=>std::process::ExitCode::SUCCESS,Err(error)=>{std::println!("FIXTURE_FAILED {error:?}");std::process::ExitCode::from(1)}}
}
