//! 父进程核同次协议、真实字节及回收；不复制UCRT/IAT/流设置算法。
use std::{fs::{self,File},io::{Read,Write},path::Path,process::{Command,Stdio},sync::mpsc,thread,time::{Duration,SystemTime,UNIX_EPOCH}};
use super::{fixture_error::FixtureError,protocol::{self,Event,Frame},protocol_tag::Tag,linkage,lifecycle::{ChildLifetime,ReaderEnd}};
struct RecordedRead<R>{source:R,raw:File}
impl<R:Read> Read for RecordedRead<R> {fn read(&mut self,buffer:&mut[u8])->std::io::Result<usize>{let n=self.source.read(buffer)?;self.raw.write_all(&buffer[..n])?;Ok(n)}}
fn stamp()->u128 {SystemTime::now().duration_since(UNIX_EPOCH).map(|v|v.as_millis()).unwrap_or(0)}
fn receive(receiver:&mpsc::Receiver<Event>,tag:Tag)->Result<Frame,FixtureError> {
    match receiver.recv_timeout(Duration::from_secs(10)).map_err(|_|FixtureError::Timeout)?? {Some(frame) if frame.tag==tag=>Ok(frame),_=>Err(FixtureError::Protocol)}
}
fn verify_record(bytes:&[u8])->Result<(),FixtureError> {
    let text=std::str::from_utf8(bytes).map_err(|_|FixtureError::Unexpected)?;
    if !text.starts_with("host:[CDGK-DIAG/1 BEGIN]")||text.matches("[CDGK-DIAG/1 BEGIN]").count()!=1||text.matches("[CDGK-DIAG/1 END]").count()!=1{return Err(FixtureError::Unexpected);}
    for fact in ["ErrorCode::ContractMismatch=2","Operation::RationalNormalize","模块: cosmos-numeric","Site::InputPreparation","ErrorStage::InputValidation=1",
        "原始输入索引(从0起): 不适用","Position::NotApplicable","Cleanup::NoStorageAcquired","Trigger::ZeroDivisor","Input::NaturalPair",
        "左输入位长: 未取得","右输入位长: 未取得","左输入limb数: 未取得","右输入limb数: 未取得","输出位许可: 不适用","完整输出槽数: 不适用","已初始化槽数: 不适用",
        "Resource::WorkingSetPlan","规划借用字节(B): 未取得","规划控制字节(B): 未取得","规划动态峰值字节(B): 未取得","拟预留字节(B): 未取得","内部额度字节(B): 未取得","Publication::NotPublished"] {
        if !text.contains(fact){return Err(FixtureError::Unexpected);}
    }
    if text.contains("Resource::Observed")||text.contains("LedgerStateFact::")||text.contains("ErrorCode::Cancelled"){return Err(FixtureError::Unexpected);}Ok(())
}
#[derive(Clone,Copy,Debug)]
enum Fault {None,BeforeReader,AfterReader}
#[derive(Clone,Copy,Debug)]
enum CaseFailure {Fixture(FixtureError),Io {kind:std::io::ErrorKind,raw:Option<i32>},InjectedBeforeReader,InjectedAfterReader}
impl From<FixtureError> for CaseFailure {fn from(error:FixtureError)->Self {Self::Fixture(error)}}
impl From<std::io::Error> for CaseFailure {fn from(error:std::io::Error)->Self {Self::Io {kind:error.kind(),raw:error.raw_os_error()}}}

fn run_case(name:&str,gate:&str,directory:&Path,fault:Fault)->Result<(),FixtureError> {
    fs::create_dir(directory)?;let prefix=name=="prefix_cancel_then_zero";let executable=std::env::current_exe()?;let started=stamp();
    fs::write(directory.join("child-command.txt"),format!("file={}\narguments=--child {name} 0 0\ncwd={}\nstarted_unix_ms={started}\nfault={fault:?}\n",executable.display(),std::env::current_dir()?.display()))?;
    // 所有可前移文件和通道均在spawn之前准备；失败时尚无子进程责任。
    let raw=File::create(directory.join("child.stdout.bin"))?;
    let reap_log=File::create(directory.join("reap.txt"))?;
    let mut outcome_log=File::create(directory.join("outcome.txt"))?;
    let (sender,receiver)=mpsc::sync_channel(8);
    let mut command=Command::new(&executable);command.args(["--child",name,"0","0"]).stdin(Stdio::piped()).stdout(Stdio::piped());
    let stderr_path=directory.join("stderr.bin");let mut pipe_reader=None;
    if prefix {command.stderr(Stdio::from(File::create(&stderr_path)?));}else{let (reader,writer)=std::io::pipe()?;pipe_reader=Some(reader);command.stderr(Stdio::from(writer));}
    let child=command.spawn()?;
    // spawn之后立即无失败地接管；此后所有可失败步骤均在同一result内。
    let mut owner=ChildLifetime::new(child,reap_log);
    drop(command);let pid=owner.id();
    let result:Result<(),CaseFailure>=(||{
        if owner.try_wait()?.is_some(){return Err(FixtureError::Child.into());}
        if matches!(fault,Fault::BeforeReader){return Err(CaseFailure::InjectedBeforeReader);}
        let source=owner.take_stdout().ok_or(FixtureError::Child)?;
        let output=RecordedRead {source,raw};
        let reader=thread::Builder::new().spawn(move||protocol::reader(output,sender))?;
        owner.set_reader(reader);
        let ready=receive(&receiver,Tag::Ready)?;fs::write(directory.join("ready.bin"),&ready.data[..ready.len])?;
        fs::write(directory.join("linkage.txt"),linkage::check_frame(&ready.data[..ready.len],pid,gate)?)?;
        if owner.try_wait()?.is_some(){return Err(FixtureError::Child.into());}
        if matches!(fault,Fault::AfterReader){return Err(CaseFailure::InjectedAfterReader);}
        if prefix {
            if !fs::read(&stderr_path)?.is_empty(){return Err(FixtureError::Unexpected.into());}
            protocol::send(owner.input().ok_or(FixtureError::Child)?,Tag::Go,&[])?;
            let done=receive(&receiver,Tag::Done)?;fs::write(directory.join("cancel.done.bin"),&done.data[..done.len])?;
            if &done.data[..done.len]!=b"phase=cancel; error=Error { code: Cancelled, stage: None, input_index: None }"||owner.try_wait()?.is_some()||!fs::read(&stderr_path)?.is_empty(){return Err(FixtureError::Unexpected.into());}
            fs::write(directory.join("cancel-before-exit.txt"),"child_alive=1; stderr_bytes=0; buffered_host_prefix_not_flushed=1\n")?;
        }else{drop(pipe_reader.take());fs::write(directory.join("pipe-state.txt"),"unique_read_end_closed_after_READY=true; child_FILE_fd_write_end_remain_valid=true; stderr_bytes_unobservable_after_close=true\n")?;}
        protocol::send(owner.input().ok_or(FixtureError::Child)?,Tag::Go,&[])?;
        let done=receive(&receiver,Tag::Done)?;fs::write(directory.join("zero.done.bin"),&done.data[..done.len])?;
        if &done.data[..done.len]!=b"phase=zero; error=Error { code: ContractMismatch, stage: Some(InputValidation), input_index: None }"||owner.try_wait()?.is_some(){return Err(FixtureError::Unexpected.into());}
        if prefix {let actual=fs::read(&stderr_path)?;verify_record(&actual)?;fs::write(directory.join("bytes-before-exit.txt"),format!("child_alive=1; bytes={}; records=1; BEGIN=1; END=1; host_prefix_flushed=1\n",actual.len()))?;}
        protocol::send(owner.input().ok_or(FixtureError::Child)?,Tag::Exit,&[])?;owner.close_input();
        match receiver.recv_timeout(Duration::from_secs(10)).map_err(|_|FixtureError::Timeout)?? {None=>Ok(()),Some(_)=>Err(FixtureError::Protocol.into())}
    })();
    drop(pipe_reader.take());
    let cleanup=owner.finish(result.is_err());
    // 原始失败和完整清理终态分开记录；日志自身失败发生在全部可执行回收之后。
    std::println!("case={name}; fault={fault:?}; pid={pid}; original={result:?}; cleanup={cleanup:?}");
    let write_error=writeln!(&mut outcome_log,"pid={pid}; started_unix_ms={started}; completed_unix_ms={}; original={result:?}; cleanup={cleanup:?}",stamp()).err();
    let flush_error=outcome_log.flush().err();
    if write_error.is_some()||flush_error.is_some(){std::println!("outcome_log_write={write_error:?}; outcome_log_flush={flush_error:?}");return Err(FixtureError::Io);}
    if !cleanup.completed(){return Err(FixtureError::Reap);}
    let expected=match fault {Fault::None=>result.is_ok(),Fault::BeforeReader=>matches!(result,Err(CaseFailure::InjectedBeforeReader)),Fault::AfterReader=>matches!(result,Err(CaseFailure::InjectedAfterReader))};
    if !expected {return match result {Err(CaseFailure::Fixture(error))=>Err(error),Err(CaseFailure::Io {..})=>Err(FixtureError::Io),_=>Err(FixtureError::Unexpected)};}
    if matches!(fault,Fault::None) {
        if cleanup.status.and_then(|status|status.code())!=Some(0){return Err(FixtureError::Child);}
        std::println!("scenario={name} passed=1 pid={pid} exit=0 reaped=1 reader_joined=1");
    }else{
        let reader_expected=match fault {Fault::BeforeReader=>matches!(cleanup.reader,ReaderEnd::NotCreated),Fault::AfterReader=>matches!(cleanup.reader,ReaderEnd::Joined),Fault::None=>false};
        if !reader_expected||!cleanup.kill_attempted{return Err(FixtureError::Unexpected);}
        std::println!("lifecycle_fault={fault:?} passed=1 pid={pid} original={result:?} reaped=1 wait_confirmed=1 reader={:?}",cleanup.reader);
    }
    Ok(())
}
pub fn run(args:&[String])->Result<(),FixtureError> {
    let fault_group=args.len()==5&&args[4]=="--lifecycle-faults";
    if (!fault_group&&args.len()!=4)||args[0]!="--gate"||args[2]!="--evidence"{return Err(FixtureError::Unexpected);}
    if fs::metadata(&args[1])?.len()>4096{return Err(FixtureError::Linkage);}let gate=fs::read_to_string(&args[1])?;let directory=Path::new(&args[3]);fs::create_dir_all(directory)?;
    if fault_group {
        run_case("prefix_cancel_then_zero",&gate,&directory.join("before-reader"),Fault::BeforeReader)?;
        run_case("prefix_cancel_then_zero",&gate,&directory.join("after-reader"),Fault::AfterReader)?;
        std::println!("real_numeric_lifecycle_faults_passed=2 failed=0");
    }else{
        for name in ["prefix_cancel_then_zero","write_pipe_zero"] {run_case(name,&gate,&directory.join(name),Fault::None)?;}
        std::println!("real_numeric_scenarios_passed=2 failed=0");
    }
    Ok(())
}
