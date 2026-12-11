use std::{io::{Read,Write},sync::mpsc::SyncSender};
use super::{fixture_error::FixtureError,protocol_tag::Tag};
pub const MAX:usize=131072;
pub struct Frame {pub tag:Tag,pub len:usize,pub data:Box<[u8;MAX]>}
pub type Event=core::result::Result<Option<Frame>,FixtureError>;

pub fn send(writer:&mut impl Write,tag:Tag,payload:&[u8])->core::result::Result<(),FixtureError> {
    if payload.len()>MAX {return Err(FixtureError::Protocol);}
    writer.write_all(&[tag as u8])?;writer.write_all(&(payload.len() as u32).to_le_bytes())?;
    writer.write_all(payload)?;writer.flush()?;Ok(())
}
pub fn read(reader:&mut impl Read)->Event {
    let mut first=[0u8;1];
    if reader.read(&mut first)?==0 {return Ok(None);}
    let tag=match first[0]{1=>Tag::Ready,2=>Tag::Go,3=>Tag::Done,4=>Tag::Exit,_=>return Err(FixtureError::Protocol)};
    let mut len=[0u8;4];reader.read_exact(&mut len)?;let len=u32::from_le_bytes(len) as usize;
    if len>MAX{return Err(FixtureError::Protocol);}
    let mut data=Box::new([0u8;MAX]);reader.read_exact(&mut data[..len])?;
    Ok(Some(Frame {tag,len,data}))
}
/// 固定帧与有限事件计数；队列 8，最多发送 6 个帧及一个终态，不无限累计。
pub fn reader(mut source:impl Read,sender:SyncSender<Event>)->core::result::Result<(),FixtureError> {
    for _ in 0..6 {
        let event=read(&mut source);let stop=!matches!(&event,Ok(Some(_)));
        sender.send(event).map_err(|_|FixtureError::Protocol)?;
        if stop{return Ok(());}
    }
    sender.send(Err(FixtureError::Protocol)).map_err(|_|FixtureError::Protocol)?;
    Err(FixtureError::Protocol)
}
