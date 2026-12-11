use std::{sync::mpsc,time::{Duration,Instant},thread};
use cosmos_foundation::{Error,ErrorCode,ErrorStage};
use cosmos_diagnostics::StderrOutcome as O;
use super::{fixture_error::FixtureError,scenario::{Scenario,FIRST,SECOND},linkage,setup,protocol::{self,Event},protocol_tag::Tag,resource};

fn original(index:u64)->Error {
    Error {code:ErrorCode::CoordinateOutOfRange,stage:Some(ErrorStage::CandidateConstruction),input_index:Some(index)}
}
fn expected(s:Scenario)->O {match s{Scenario::WritePipe=>O::WriteNotComplete,Scenario::FlushPipe=>O::FlushFailed,_=>O::WrittenAndFlushed}}

fn join<T>(handle:thread::JoinHandle<T>)->Result<T,FixtureError> {
    let until=Instant::now()+Duration::from_secs(5);
    while !handle.is_finished() && Instant::now()<until {thread::sleep(Duration::from_millis(5));}
    if !handle.is_finished(){return Err(FixtureError::Thread);}
    handle.join().map_err(|_|FixtureError::Thread)
}
fn receive(receiver:&mpsc::Receiver<Event>,tag:Tag)->Result<(),FixtureError> {
    match receiver.recv_timeout(Duration::from_secs(10)).map_err(|_|FixtureError::Timeout)?? {
        Some(frame) if frame.tag==tag && frame.len==0=>Ok(()),_=>Err(FixtureError::Protocol)
    }
}
fn one(bytes:&'static[u8],index:u64,scenario:Scenario)->Result<String,FixtureError> {
    let original=original(index);
    // Safety：本子 setup 与 eager 产物门禁保证公开 unsafe 宿主前件；不改
    // 模式/流/fd/buffer/handler，同线程同步执行至解锁，字节为静态只读记录。
    let value=unsafe {resource::run_host(bytes,original,if scenario==Scenario::Budget{1}else{0})};
    resource::checked_report(bytes,original,if scenario==Scenario::Budget{None}else{Some(expected(scenario))},&value)
}

fn concurrent()->Result<String,FixtureError> {
    let (ready_tx,ready_rx)=mpsc::sync_channel(2);
    let (go_a_tx,go_a_rx)=mpsc::sync_channel(1);
    let (go_b_tx,go_b_rx)=mpsc::sync_channel(1);
    let ready_a=ready_tx.clone();
    let a=thread::spawn(move||{
        let original=original(71);
        ready_a.send(()).map_err(|_|FixtureError::Thread)?;
        go_a_rx.recv_timeout(Duration::from_secs(10)).map_err(|_|FixtureError::Timeout)?;
        // Safety：全局测试设置在创建线程前固定，两个线程各自同步执行完整
        // 门禁/同 FILE 锁；独立 Error/ledger/记录，不持锁跨握手。
        let output=unsafe {resource::run_host(FIRST,original,0)};
        resource::checked_report(FIRST,original,Some(O::WrittenAndFlushed),&output)
    });
    let b=thread::spawn(move||{
        let original=original(72);
        ready_tx.send(()).map_err(|_|FixtureError::Thread)?;
        go_b_rx.recv_timeout(Duration::from_secs(10)).map_err(|_|FixtureError::Timeout)?;
        // Safety：与线程 a 相同的稳定部署；各线程取得自身 PTD 后使用同流锁。
        let output=unsafe {resource::run_host(SECOND,original,0)};
        resource::checked_report(SECOND,original,Some(O::WrittenAndFlushed),&output)
    });
    for _ in 0..2 {ready_rx.recv_timeout(Duration::from_secs(10)).map_err(|_|FixtureError::Timeout)?;}
    go_a_tx.send(()).map_err(|_|FixtureError::Thread)?;go_b_tx.send(()).map_err(|_|FixtureError::Thread)?;
    let first=join(a)??;let second=join(b)??;Ok(first+"\n"+&second)
}

pub fn run(scenario:Scenario)->Result<(),FixtureError> {
    // Safety：脚本已在本配置运行前核八槽/生产调用/普通 eager 导入；本子无
    // hook/delay/unload。helper 只在验证设施中查询地址归属。
    let evidence=unsafe {linkage::capture_imports()}?;
    // Safety：此时尚无 stderr IO/子线程；本次设置保活至子进程退出。
    unsafe {setup::prepare(scenario,&evidence)}?;
    let (sender,receiver)=mpsc::sync_channel(8);
    let reader=thread::spawn(move||protocol::reader(std::io::stdin(),sender));
    let mut stdout=std::io::stdout();
    protocol::send(&mut stdout,Tag::Ready,&linkage::encode(&evidence))?;
    receive(&receiver,Tag::Go)?;
    let report=if scenario==Scenario::Concurrent {concurrent()?} else {
        let first=one(FIRST,71,scenario)?;
        if scenario.pipe() {
            // 新线程/新记录的独立调用只验证失败后锁已释放，不补写原条。
            let worker=thread::spawn(move||one(SECOND,72,scenario));
            first+"\n"+&join(worker)??
        } else {first}
    };
    protocol::send(&mut stdout,Tag::Done,report.as_bytes())?;
    receive(&receiver,Tag::Exit)?;
    match receiver.recv_timeout(Duration::from_secs(10)).map_err(|_|FixtureError::Timeout)?? {
        None=>{},Some(_)=>return Err(FixtureError::Protocol)
    }
    join(reader)??;Ok(())
}
