//! 本验证宿主的唯一Child回收责任；不把一步OS失败变成后继清理的早退。
use std::{fs::File,io::{self,Write},process::{Child,ChildStdin,ChildStdout,ExitStatus},thread,time::{Duration,Instant}};
use super::fixture_error::FixtureError;

#[derive(Clone,Copy,Debug)]
pub(super) struct IoFailure {kind:io::ErrorKind,raw:Option<i32>}
impl IoFailure {fn from(error:io::Error)->Self {Self {kind:error.kind(),raw:error.raw_os_error()}}}
#[derive(Clone,Copy,Debug)]
pub(super) enum ReaderEnd {NotCreated,Joined,WorkerError(FixtureError),Panicked,TimedOut}
#[derive(Debug)]
pub(super) struct Cleanup {
    pub(super) pid:u32,pub(super) status:Option<ExitStatus>,pub(super) reaped:bool,
    pub(super) probe_error:Option<IoFailure>,pub(super) kill_attempted:bool,pub(super) kill_error:Option<IoFailure>,
    pub(super) deadline_kill_attempted:bool,pub(super) deadline_kill_error:Option<IoFailure>,pub(super) poll_error:Option<IoFailure>,
    pub(super) poll_timed_out:bool,pub(super) wait_error:Option<IoFailure>,pub(super) reader:ReaderEnd,
    pub(super) log_write_error:Option<IoFailure>,pub(super) log_flush_error:Option<IoFailure>,pub(super) fallback:bool,
}
impl Cleanup {
    pub(super) fn completed(&self)->bool {
        self.reaped&&self.status.is_some()&&self.probe_error.is_none()&&self.kill_error.is_none()&&self.deadline_kill_error.is_none()
            &&self.poll_error.is_none()&&!self.poll_timed_out&&self.wait_error.is_none()&&self.log_write_error.is_none()&&self.log_flush_error.is_none()
            &&matches!(self.reader,ReaderEnd::NotCreated|ReaderEnd::Joined)
    }
}

/// spawn成功后的首个无失败接管；未建reader与已建reader均由同一责任收尾。
/// cleanup中每步单独记错，poll和join各有界；只有真实wait成功才记reaped。
/// 未显式结束的unwind路径由Drop做同一有界收尾，不因Child析构而声称已回收。
pub(super) struct ChildLifetime {
    child:Child,reader:Option<thread::JoinHandle<Result<(),FixtureError>>>,log:File,finished:bool,
}
impl ChildLifetime {
    pub(super) fn new(child:Child,log:File)->Self {Self {child,reader:None,log,finished:false}}
    pub(super) fn id(&self)->u32 {self.child.id()}
    pub(super) fn input(&mut self)->Option<&mut ChildStdin> {self.child.stdin.as_mut()}
    pub(super) fn close_input(&mut self) {drop(self.child.stdin.take());}
    pub(super) fn take_stdout(&mut self)->Option<ChildStdout> {self.child.stdout.take()}
    pub(super) fn try_wait(&mut self)->io::Result<Option<ExitStatus>> {self.child.try_wait()}
    pub(super) fn set_reader(&mut self,reader:thread::JoinHandle<Result<(),FixtureError>>) {self.reader=Some(reader);}

    fn poll(&mut self,report:&mut Cleanup)->Option<ExitStatus> {
        let until=Instant::now()+Duration::from_secs(5);
        loop {
            match self.child.try_wait() {
                Ok(Some(status))=>return Some(status),Ok(None)=>{},
                Err(error)=>{if report.poll_error.is_none(){report.poll_error=Some(IoFailure::from(error));}}
            }
            if Instant::now()>=until{return None;}thread::sleep(Duration::from_millis(5));
        }
    }
    pub(super) fn finish(&mut self,original_failed:bool)->Cleanup {self.cleanup(original_failed,false)}

    fn cleanup(&mut self,original_failed:bool,fallback:bool)->Cleanup {
        let mut report=Cleanup {pid:self.child.id(),status:None,reaped:false,probe_error:None,kill_attempted:false,kill_error:None,
            deadline_kill_attempted:false,deadline_kill_error:None,poll_error:None,poll_timed_out:false,wait_error:None,
            reader:ReaderEnd::NotCreated,log_write_error:None,log_flush_error:None,fallback};
        match self.child.try_wait() {Ok(status)=>report.status=status,Err(error)=>report.probe_error=Some(IoFailure::from(error))}
        // 故障时先在控制输入仍保活时终止，避免EOF让等待GO的子进程与kill竞争。
        if report.status.is_none()&&(original_failed||report.probe_error.is_some()) {
            report.kill_attempted=true;
            if let Err(error)=self.child.kill(){report.kill_error=Some(IoFailure::from(error));}
        }
        self.close_input();drop(self.child.stdout.take());
        if report.status.is_none(){report.status=self.poll(&mut report);if report.status.is_none(){report.poll_timed_out=true;}}
        if report.status.is_none() {
            report.deadline_kill_attempted=true;
            if let Err(error)=self.child.kill(){report.deadline_kill_error=Some(IoFailure::from(error));}
            report.status=self.poll(&mut report);
        }
        if report.status.is_some() {
            // 已由try_wait实际观察终止，wait不会等待一个仍未知存活的进程。
            match self.child.wait(){Ok(status)=>{report.status=Some(status);report.reaped=true;},Err(error)=>report.wait_error=Some(IoFailure::from(error))}
        } else {report.poll_timed_out=true;}
        // 前面任何OS错误均不能跳过reader；仅完成的线程才实际join。
        if let Some(reader)=self.reader.take() {
            let until=Instant::now()+Duration::from_secs(5);
            while !reader.is_finished()&&Instant::now()<until {thread::sleep(Duration::from_millis(5));}
            report.reader=if reader.is_finished() {match reader.join(){Ok(Ok(()))=>ReaderEnd::Joined,Ok(Err(error))=>ReaderEnd::WorkerError(error),Err(_)=>ReaderEnd::Panicked}}
                else {ReaderEnd::TimedOut};
        }
        if let Err(error)=writeln!(&mut self.log,"cleanup={report:?}"){report.log_write_error=Some(IoFailure::from(error));}
        if let Err(error)=self.log.flush(){report.log_flush_error=Some(IoFailure::from(error));}
        self.finished=true;
        report
    }
}
impl Drop for ChildLifetime {fn drop(&mut self){if !self.finished {let _report=self.cleanup(true,true);}}}
