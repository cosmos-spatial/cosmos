//! 两个最终消费者场景；输入在子进程运行期解析，不以常量替代实际公开调用。
use std::{sync::mpsc,thread,time::{Duration,Instant}};
use cosmos_foundation::{CancellationState,Error,ErrorCode,ErrorStage};
use cosmos_numeric::{create_rational_from_i128,create_rational_from_i128_with_cancellation};
use super::{fixture_error::FixtureError,linkage,setup,scenario::Scenario,protocol::{self,Event},protocol_tag::Tag};
fn receive(receiver:&mpsc::Receiver<Event>,tag:Tag)->Result<(),FixtureError> {
    match receiver.recv_timeout(Duration::from_secs(10)).map_err(|_|FixtureError::Timeout)?? {
        Some(frame) if frame.tag==tag&&frame.len==0=>Ok(()),_=>Err(FixtureError::Protocol)
    }
}
fn join<T>(handle:thread::JoinHandle<T>)->Result<T,FixtureError> {
    let until=Instant::now()+Duration::from_secs(5);
    while !handle.is_finished()&&Instant::now()<until{thread::sleep(Duration::from_millis(5));}
    if !handle.is_finished(){return Err(FixtureError::Thread);}handle.join().map_err(|_|FixtureError::Thread)
}
pub fn run(args:&[String])->Result<(),FixtureError> {
    if args.len()!=3{return Err(FixtureError::Unexpected);}
    let prefix=match args[0].as_str(){"prefix_cancel_then_zero"=>true,"write_pipe_zero"=>false,_=>return Err(FixtureError::Unexpected)};
    let numerator=args[1].parse::<i128>().map_err(|_|FixtureError::Unexpected)?;
    let denominator=args[2].parse::<i128>().map_err(|_|FixtureError::Unexpected)?;
    if numerator!=0||denominator!=0{return Err(FixtureError::Unexpected);}
    // Safety：本次已通过生产八调用/普通eager IAT门禁；无hook、delay或卸载。
    let evidence=unsafe {linkage::capture_imports()}?;
    // Safety：首次stderr IO及创建线程前设置；同一FILE/fd/缓冲保活且之后稳定。
    unsafe {setup::prepare(if prefix {Scenario::Prefix}else{Scenario::WritePipe},&evidence)}?;
    let (sender,receiver)=mpsc::sync_channel(8);
    let reader=thread::Builder::new().spawn(move||protocol::reader(std::io::stdin(),sender)).map_err(|_|FixtureError::Thread)?;
    let mut output=std::io::stdout();protocol::send(&mut output,Tag::Ready,&linkage::encode(&evidence))?;
    receive(&receiver,Tag::Go)?;
    if prefix {
        let state=CancellationState::new();state.request_cancel();
        let error=match create_rational_from_i128_with_cancellation(numerator,denominator,&state){Err(error)=>error,Ok(_)=>return Err(FixtureError::Unexpected)};
        if error!=Error::new(ErrorCode::Cancelled){return Err(FixtureError::Unexpected);}
        protocol::send(&mut output,Tag::Done,format!("phase=cancel; error={error:?}").as_bytes())?;
        receive(&receiver,Tag::Go)?;
    }
    let error=match create_rational_from_i128(numerator,denominator){Err(error)=>error,Ok(_)=>return Err(FixtureError::Unexpected)};
    if error!=(Error {code:ErrorCode::ContractMismatch,stage:Some(ErrorStage::InputValidation),input_index:None}){return Err(FixtureError::Unexpected);}
    protocol::send(&mut output,Tag::Done,format!("phase=zero; error={error:?}").as_bytes())?;
    receive(&receiver,Tag::Exit)?;
    match receiver.recv_timeout(Duration::from_secs(10)).map_err(|_|FixtureError::Timeout)?? {None=>{},Some(_)=>return Err(FixtureError::Protocol)}
    join(reader)??;Ok(())
}
