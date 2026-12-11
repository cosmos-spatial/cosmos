#![deny(unsafe_op_in_unsafe_fn)]
//! 仅一个真实新场景；准确复用既有CRT设置/八导入及Ready-Go-Done-Exit协议。

#[path="terminal_process/parent.rs"] mod parent;
#[path="terminal_process/child.rs"] mod child;
#[path="terminal_process/resource.rs"] mod resource;
#[path="terminal_process/cost.rs"] mod cost;
#[path="ucrt_process/setup.rs"] mod setup;
#[path="ucrt_process/linkage.rs"] mod linkage;
#[path="ucrt_process/import_slots.rs"] mod import_slots;
#[path="ucrt_process/protocol.rs"] mod protocol;
#[path="ucrt_process/protocol_tag.rs"] mod protocol_tag;
#[path="ucrt_process/scenario.rs"] mod scenario;
#[path="ucrt_process/fixture_error.rs"] mod fixture_error;

fn main() -> std::process::ExitCode {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let result = if args.as_slice() == ["--child"] { child::run() } else { parent::run(&args) };
    match result {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            println!("TERMINAL_FIXTURE_FAILED {error:?}");
            std::process::ExitCode::from(1)
        }
    }
}
