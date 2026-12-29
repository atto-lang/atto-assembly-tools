#![forbid(unsafe_code)]
use std::{env,fs,io::{self,Read}};
fn main() -> Result<(), Box<dyn std::error::Error>> {
 let path = env::args_os().nth(1).ok_or("usage: atto-asm-inspect FILE")?;
 let mut b = Vec::new(); fs::File::open(path)?.take(65537).read_to_end(&mut b)?;
 if b.len()>65536 || !b.starts_with(b"ATAB\0") { return Err(io::Error::new(io::ErrorKind::InvalidData,"invalid header or size").into()); }
 println!("experimental ATAB v0; {} bytes; header only, NOT validated", b.len()); Ok(())
}
