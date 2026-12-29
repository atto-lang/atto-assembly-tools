#![forbid(unsafe_code)]
use std::{env, fs::File, io::Read};

fn inspect(input: impl Read) -> Result<String, Box<dyn std::error::Error>> {
    let mut bytes = Vec::new();
    input.take(65537).read_to_end(&mut bytes)?;
    atto_assembly_validator::validate(&bytes)?;
    let abi = if bytes[4] >= 2 { "atto_entry_checked" } else { "atto_entry" };
    Ok(format!("ATAB v{} | {} bytes | validated | {abi}", bytes[4], bytes.len()))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args_os().skip(1);
    let path = args.next().ok_or("usage: atto-asm-inspect FILE")?;
    if args.next().is_some() { return Err("expected one file".into()); }
    println!("{}", inspect(File::open(path)?)?);
    Ok(())
}

#[test]
fn validate_the_entire_input() {
    assert!(inspect(&b"ATAB\0"[..]).is_err());
    assert!(inspect(&b"ATAB\x02\x01\0\0\0\0\xff"[..]).unwrap().ends_with("checked"));
    assert!(inspect(&b"ATAB\x02\x01\0\0\0\0\xff\0"[..]).is_err());
    assert!(inspect(std::io::repeat(0)).is_err());
}
