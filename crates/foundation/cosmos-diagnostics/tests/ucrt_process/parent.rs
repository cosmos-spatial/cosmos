use std::{fs::{self,File},path::Path,process::{Command,Stdio,Child},sync::mpsc,thread,time::{Duration,Instant}};
use super::{fixture_error::FixtureError,scenario::{Scenario,PREFIX,FIRST,SECOND},protocol::{self,Event,Frame},protocol_tag::Tag,linkage,cost};

fn receive(receiver:&mpsc::Receiver<Event>,tag:Tag)->Result<Frame,FixtureError> {
    match receiver.recv_timeout(Duration::from_secs(10)).map_err(|_|FixtureError::Timeout)?? {
        Some(frame) if frame.tag==tag=>Ok(frame),_=>Err(FixtureError::Protocol)
    }
}
fn poll(child:&mut Child)->Result<bool,FixtureError> {
    let until=Instant::now()+Duration::from_secs(5);
    loop {if child.try_wait()?.is_some(){return Ok(true);}if Instant::now()>=until{return Ok(false);}thread::sleep(Duration::from_millis(5));}
}

fn run_case(scenario:Scenario,gate:&str,directory:&Path)->Result<(),FixtureError> {
    fs::create_dir(directory)?;
    let executable=std::env::current_exe()?;
    fs::write(directory.join("child-command.txt"),format!("file={}\narguments=--child {}\n",executable.display(),scenario.name()))?;
    let mut command=Command::new(&executable);
    command.args(["--child",scenario.name()]).stdin(Stdio::piped()).stdout(Stdio::piped());
    let mut pipe_reader=None;
    let stderr_path=directory.join("stderr.bin");
    if scenario.pipe() {
        let (reader,writer)=std::io::pipe()?;
        pipe_reader=Some(reader);command.stderr(Stdio::from(writer));
    } else {command.stderr(Stdio::from(File::create(&stderr_path)?));}
    let mut child=command.spawn()?;
    drop(command); // spawn 后立即释放 Command 保留的父 writer。
    let pid=child.id();
    let mut input=child.stdin.take();
    let output=child.stdout.take().ok_or(FixtureError::Child)?;
    let (sender,receiver)=mpsc::sync_channel(8);
    let reader=thread::spawn(move||protocol::reader(output,sender));
    let result=(||{
        let ready=receive(&receiver,Tag::Ready)?;
        fs::write(directory.join("ready.bin"),&ready.data[..ready.len])?;
        let report=linkage::check_frame(&ready.data[..ready.len],pid,gate)?;
        fs::write(directory.join("linkage.txt"),report)?;
        if child.try_wait()?.is_some(){return Err(FixtureError::Child);}
        if scenario==Scenario::Prefix && !fs::read(&stderr_path)?.is_empty(){return Err(FixtureError::Unexpected);}
        // 父保有唯一读端，到 READY 后才关闭；子 FILE/fd/写端全程保持有效。
        drop(pipe_reader.take());
        protocol::send(input.as_mut().ok_or(FixtureError::Child)?,Tag::Go,&[])?;
        let done=receive(&receiver,Tag::Done)?;
        fs::write(directory.join("done.txt"),&done.data[..done.len])?;
        if child.try_wait()?.is_some(){return Err(FixtureError::Child);}
        if !scenario.pipe() {
            let actual=fs::read(&stderr_path)?;
            let expected=match scenario {
                Scenario::Prefix=>[PREFIX,FIRST].concat(),Scenario::Budget=>Vec::new(),
                Scenario::Concurrent=>[FIRST,SECOND].concat(),_=>return Err(FixtureError::Unexpected)
            };
            if actual!=expected && !(scenario==Scenario::Concurrent && actual==[SECOND,FIRST].concat()) {
                return Err(FixtureError::Unexpected);
            }
            fs::write(directory.join("bytes-before-exit.txt"),format!("verified exact bytes={} child_alive=1\n",actual.len()))?;
        }
        protocol::send(input.as_mut().ok_or(FixtureError::Child)?,Tag::Exit,&[])?;
        drop(input.take());
        match receiver.recv_timeout(Duration::from_secs(10)).map_err(|_|FixtureError::Timeout)?? {
            None=>Ok(()),Some(_)=>Err(FixtureError::Protocol)
        }
    })();
    drop(input.take());
    drop(pipe_reader.take());
    let mut cleanup=String::new();
    let mut reaped=false;
    let mut exit=None;
    let cleanup_result=(||{
        if result.is_err() {
            if child.try_wait()?.is_none(){child.kill()?;cleanup.push_str("kill=1\n");}
        }
        reaped=poll(&mut child)?;
        if !reaped {
            child.kill()?;cleanup.push_str("deadline_kill=1\n");reaped=poll(&mut child)?;
        }
        if !reaped{return Err(FixtureError::Reap);}
        exit=child.wait()?.code();
        let until=Instant::now()+Duration::from_secs(5);
        while !reader.is_finished() && Instant::now()<until{thread::sleep(Duration::from_millis(5));}
        if !reader.is_finished(){return Err(FixtureError::Thread);}
        reader.join().map_err(|_|FixtureError::Thread)??;
        Ok(())
    })();
    cleanup.push_str(&format!("pid={pid} result={result:?} reaped={reaped} exit={exit:?} reader={cleanup_result:?}\n"));
    fs::write(directory.join("reap.txt"),cleanup)?;
    cleanup_result?;result?;
    if exit!=Some(0){return Err(FixtureError::Child);}
    println!("scenario={} passed=1 pid={pid} reaped=1 reader_joined=1",scenario.name());Ok(())
}

pub fn run(args:&[String])->Result<(),FixtureError> {
    if args.len()<4 || args[0]!="--gate"||args[2]!="--evidence"{return Err(FixtureError::Unexpected);}
    if fs::metadata(&args[1])?.len()>4096{return Err(FixtureError::Linkage);}
    let gate=fs::read_to_string(&args[1])?;
    let directory=Path::new(&args[3]);fs::create_dir_all(directory)?;
    cost::verify()?;
    let selected=if args.len()==6 && args[4]=="--scenario" {Some(Scenario::parse(&args[5]).ok_or(FixtureError::Unexpected)?)}
        else if args.len()==4{None}else{return Err(FixtureError::Unexpected);};
    let mut count=0;
    for scenario in Scenario::ALL {
        if selected.is_some()&&selected!=Some(scenario){continue;}
        run_case(scenario,&gate,&directory.join(scenario.name()))?;count+=1;
    }
    println!("real_scenarios_passed={count} failed=0");Ok(())
}
