#![deny(unsafe_op_in_unsafe_fn)]
//! harness=false 的有限真实进程验证入口；所有子进程错误通过 stdout 协议交付。

#[path="ucrt_process/parent.rs"] mod parent;
#[path="ucrt_process/child.rs"] mod child;
#[path="ucrt_process/scenario.rs"] mod scenario;
#[path="ucrt_process/protocol.rs"] mod protocol;
#[path="ucrt_process/protocol_tag.rs"] mod protocol_tag;
#[path="ucrt_process/fixture_error.rs"] mod fixture_error;
#[path="ucrt_process/setup.rs"] mod setup;
#[path="ucrt_process/linkage.rs"] mod linkage;
#[path="ucrt_process/import_slots.rs"] mod import_slots;
#[path="ucrt_process/resource.rs"] mod resource;
#[path="ucrt_process/cost.rs"] mod cost;

fn main()->std::process::ExitCode {
    let args=std::env::args().skip(1).collect::<Vec<_>>();
    let result=if args.first().map(String::as_str)==Some("--child") {
        match args.get(1).and_then(|s|scenario::Scenario::parse(s)) {
            Some(value)=>child::run(value),None=>Err(fixture_error::FixtureError::Unexpected)
        }
    } else {parent::run(&args)};
    match result {Ok(())=>std::process::ExitCode::SUCCESS,Err(error)=>{
        // 子进程失败也只走 stdout；父会因协议错误保留原始帧并回收。
        println!("FIXTURE_FAILED {error:?}");std::process::ExitCode::from(1)
    }}
}
