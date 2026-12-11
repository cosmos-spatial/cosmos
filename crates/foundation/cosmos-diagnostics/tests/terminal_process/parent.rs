//! 子进程仍存活时验证刷新；stdout协议双流按原字节保留，所有退出有界回收。

use std::{fs::{self, File}, io::{Read, Write}, path::Path, process::{Command, Stdio, Child},
    sync::mpsc, thread, time::{Duration, Instant, SystemTime, UNIX_EPOCH}, os::windows::process::CommandExt};
use super::{fixture_error::FixtureError, protocol::{self, Event, Frame}, protocol_tag::Tag,
    scenario::PREFIX, linkage, child, cost};

struct Tee<R> { input: R, copy: File }
impl<R: Read> Read for Tee<R> {
    fn read(&mut self, output: &mut [u8]) -> std::io::Result<usize> {
        let count = self.input.read(output)?;
        self.copy.write_all(&output[..count])?;
        self.copy.flush()?;
        Ok(count)
    }
}

fn receive(receiver: &mpsc::Receiver<Event>, tag: Tag) -> Result<Frame, FixtureError> {
    match receiver.recv_timeout(Duration::from_secs(10)).map_err(|_| FixtureError::Timeout)?? {
        Some(frame) if frame.tag == tag => Ok(frame),
        _ => Err(FixtureError::Protocol),
    }
}

fn poll(child: &mut Child) -> Result<bool, FixtureError> {
    let until = Instant::now() + Duration::from_secs(5);
    loop {
        if child.try_wait()?.is_some() { return Ok(true); }
        if Instant::now() >= until { return Ok(false); }
        thread::sleep(Duration::from_millis(5));
    }
}

fn millis() -> u128 { SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis() }

pub fn run(args: &[String]) -> Result<(), FixtureError> {
    if args.len() != 4 || args[0] != "--gate" || args[2] != "--evidence" { return Err(FixtureError::Unexpected); }
    cost::verify()?;
    let gate = fs::read_to_string(&args[1])?;
    if gate.len() > 4096 { return Err(FixtureError::Linkage); }
    let directory = Path::new(&args[3]);
    fs::create_dir(directory)?;
    let executable = std::env::current_exe()?;
    let cwd = std::env::current_dir()?;
    let stderr_path = directory.join("stderr.bin");
    let stdout_path = directory.join("stdout.bin");
    let stdout_copy = File::create(&stdout_path)?;
    let started = millis();
    let mut command = Command::new(&executable);
    command.arg("--child").current_dir(&cwd).creation_flags(0x08000000)
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::from(File::create(&stderr_path)?));
    let mut process = command.spawn()?;
    drop(command);
    let pid = process.id();
    let mut input = None;
    let mut reader = None;
    let (sender, receiver) = mpsc::sync_channel(8);
    // spawn成功后的所有可返回准备错误进入同一result，再统一kill/reap/join。
    // reader用Builder返回启动失败；尚未取得的pipe/reader由真实Option表示。
    let result = (|| {
        fs::write(directory.join("child-command.txt"), format!(
            "file={}\narguments=--child\ncwd={}\npid={pid}\nstarted_unix_ms={started}\nstdout={}\nstderr={}\nprotocol_timeout_ms=10000\ncleanup_timeout_ms=5000\n",
            executable.display(), cwd.display(), stdout_path.display(), stderr_path.display()))?;
        input = process.stdin.take();
        let output = process.stdout.take().ok_or(FixtureError::Child)?;
        let tee = Tee { input: output, copy: stdout_copy };
        reader = Some(thread::Builder::new().name("shared-record-stdout".into())
            .spawn(move || protocol::reader(tee, sender))?);
        let ready = receive(&receiver, Tag::Ready)?;
        fs::write(directory.join("ready.bin"), &ready.data[..ready.len])?;
        let imports = linkage::check_frame(&ready.data[..ready.len], pid, &gate)?;
        fs::write(directory.join("linkage.txt"), imports)?;
        if process.try_wait()?.is_some() || !fs::read(&stderr_path)?.is_empty() { return Err(FixtureError::Child); }
        protocol::send(input.as_mut().ok_or(FixtureError::Child)?, Tag::Go, &[])?;
        let done = receive(&receiver, Tag::Done)?;
        fs::write(directory.join("done.txt"), &done.data[..done.len])?;
        if process.try_wait()?.is_some() { return Err(FixtureError::Child); }
        let expected = [PREFIX, child::expected_record()?.as_bytes()].concat();
        let actual = fs::read(&stderr_path)?;
        fs::write(directory.join("expected.bin"), &expected)?;
        if actual != expected { return Err(FixtureError::Unexpected); }
        fs::write(directory.join("bytes-before-exit.txt"), format!(
            "verified exact bytes={} child_alive=1 host_prefix=1 complete_record=1\n", actual.len()))?;
        protocol::send(input.as_mut().ok_or(FixtureError::Child)?, Tag::Exit, &[])?;
        drop(input.take());
        match receiver.recv_timeout(Duration::from_secs(10)).map_err(|_| FixtureError::Timeout)?? {
            None => Ok(()),
            Some(_) => Err(FixtureError::Protocol),
        }
    })();
    drop(input.take());
    let mut killed = false;
    let mut reaped = false;
    let mut exit = None;
    let cleanup = (|| {
        if result.is_err() && process.try_wait()?.is_none() { process.kill()?; killed = true; }
        reaped = poll(&mut process)?;
        if !reaped { process.kill()?; killed = true; reaped = poll(&mut process)?; }
        if !reaped { return Err(FixtureError::Reap); }
        exit = process.wait()?.code();
        if let Some(reader) = reader.take() {
            let until = Instant::now() + Duration::from_secs(5);
            while !reader.is_finished() && Instant::now() < until { thread::sleep(Duration::from_millis(5)); }
            if !reader.is_finished() { return Err(FixtureError::Thread); }
            reader.join().map_err(|_| FixtureError::Thread)??;
        }
        Ok(())
    })();
    fs::write(directory.join("reap.txt"), format!(
        "pid={pid} started_unix_ms={started} completed_unix_ms={} result={result:?} timeout={} killed={killed} reaped={reaped} exit={exit:?} reader={cleanup:?}\n",
        millis(), matches!(result, Err(FixtureError::Timeout))))?;
    cleanup?;
    result?;
    if exit != Some(0) { return Err(FixtureError::Child); }
    println!("shared_record_real_scenario=1 passed=1 pid={pid} reaped=1 reader_joined=1");
    Ok(())
}
