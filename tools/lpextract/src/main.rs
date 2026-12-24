//! Lists or extracts logical partitions from a raw (unsparsed) Android super image.
//! Reads metadata slot 0. Integrity is not checked here: verify the results with avbtool.

use std::fs::File;
use std::io::{self, copy, Read, Seek, SeekFrom};
use std::{env, path::Path, process};

const GEOMETRY: u64 = 4096;
const METADATA: u64 = GEOMETRY + 2 * 4096;

fn bad(m: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, m.into())
}

fn num<const N: usize>(b: &[u8], at: usize) -> io::Result<[u8; N]> {
    b.get(at..at + N).and_then(|s| s.try_into().ok()).ok_or_else(|| bad("metadata is truncated"))
}
fn u32at(b: &[u8], at: usize) -> io::Result<u32> {
    Ok(u32::from_le_bytes(num(b, at)?))
}
fn u64at(b: &[u8], at: usize) -> io::Result<u64> {
    Ok(u64::from_le_bytes(num(b, at)?))
}

#[derive(Debug, PartialEq)]
enum Extent {
    Data { offset: u64, len: u64 },
    Zero { len: u64 },
}

#[derive(Debug)]
struct Partition {
    name: String,
    extents: Vec<Extent>,
}

impl Partition {
    fn size(&self) -> u64 {
        self.extents.iter().map(|e| match e { Extent::Data { len, .. } | Extent::Zero { len } => len }).sum()
    }
}

/// `meta` starts at the metadata header.
fn parse(meta: &[u8]) -> io::Result<Vec<Partition>> {
    if u32at(meta, 0)? != 0x414C_5030 {
        return Err(bad("bad metadata magic"));
    }
    let header = u32at(meta, 8)? as usize;
    let table = |i: usize| -> io::Result<(usize, usize, usize)> {
        let at = 80 + i * 12;
        Ok((header + u32at(meta, at)? as usize, u32at(meta, at + 4)? as usize, u32at(meta, at + 8)? as usize))
    };
    let (parts, nparts, part_size) = table(0)?;
    let (exts, nexts, ext_size) = table(1)?;
    (0..nparts)
        .map(|i| {
            let p = parts + i * part_size;
            let raw: [u8; 36] = num(meta, p)?;
            let name = String::from_utf8_lossy(raw.split(|b| *b == 0).next().unwrap_or(&[])).into_owned();
            let (first, count) = (u32at(meta, p + 40)? as usize, u32at(meta, p + 44)? as usize);
            if first + count > nexts {
                return Err(bad(format!("{name}: extent out of range")));
            }
            let extents = (first..first + count)
                .map(|x| {
                    let e = exts + x * ext_size;
                    let len = u64at(meta, e)? * 512;
                    match (u32at(meta, e + 8)?, u32at(meta, e + 20)?) {
                        (0, 0) => Ok(Extent::Data { offset: u64at(meta, e + 12)? * 512, len }),
                        (1, _) => Ok(Extent::Zero { len }),
                        t => Err(bad(format!("{name}: unsupported extent {t:?}"))),
                    }
                })
                .collect::<io::Result<_>>()?;
            Ok(Partition { name, extents })
        })
        .collect()
}

fn extract(image: &mut File, p: &Partition, out: &Path) -> io::Result<()> {
    let mut f = File::options().write(true).create_new(true).open(out)?;
    for e in &p.extents {
        match e {
            Extent::Data { offset, len } => {
                image.seek(SeekFrom::Start(*offset))?;
                if copy(&mut image.by_ref().take(*len), &mut f)? != *len {
                    return Err(bad(format!("{}: image ends early", p.name)));
                }
            }
            Extent::Zero { len } => {
                copy(&mut io::repeat(0).take(*len), &mut f)?;
            }
        }
    }
    f.sync_all()
}

fn run(args: &[String]) -> io::Result<()> {
    let (image, rest) = args.split_first().ok_or_else(|| bad("usage: lpextract <super.raw> [<out dir> <partition>...]"))?;
    let mut image = File::open(image)?;
    let mut geo = [0u8; 52];
    image.seek(SeekFrom::Start(GEOMETRY))?;
    image.read_exact(&mut geo)?;
    if u32at(&geo, 0)? != 0x616C_4467 {
        return Err(bad("not a raw super image (sparse images need simg2img first)"));
    }
    let mut meta = vec![0u8; u32at(&geo, 40)? as usize];
    image.seek(SeekFrom::Start(METADATA))?;
    image.read_exact(&mut meta)?;
    let parts = parse(&meta)?;
    let Some((dir, names)) = rest.split_first() else {
        for p in &parts {
            println!("{:12} {}", p.size(), p.name);
        }
        return Ok(());
    };
    for n in names {
        let p = parts.iter().find(|p| p.name == *n).ok_or_else(|| bad(format!("no partition {n}")))?;
        extract(&mut image, p, &Path::new(dir).join(format!("{n}.img")))?;
        println!("{n}: {} bytes", p.size());
    }
    Ok(())
}

fn main() {
    if let Err(e) = run(&env::args().skip(1).collect::<Vec<_>>()) {
        eprintln!("lpextract: {e}");
        process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Vec<u8> {
        let mut m = vec![0u8; 128 + 52 + 48];
        let mut put = |at: usize, b: &[u8]| m[at..at + b.len()].copy_from_slice(b);
        put(0, &0x414C_5030u32.to_le_bytes());
        put(8, &128u32.to_le_bytes());
        for (i, v) in [0u32, 1, 52, 52, 2, 24].iter().enumerate() {
            put(80 + i * 4, &v.to_le_bytes());
        }
        put(128, b"vendor_a");
        put(128 + 44, &2u32.to_le_bytes());
        put(180, &8u64.to_le_bytes());
        put(192, &2048u64.to_le_bytes());
        put(204, &4u64.to_le_bytes());
        put(212, &1u32.to_le_bytes());
        m
    }

    #[test]
    fn reads_partitions() {
        let p = &parse(&sample()).unwrap()[0];
        assert_eq!((p.name.as_str(), p.size()), ("vendor_a", 12 * 512));
        assert_eq!(p.extents[0], Extent::Data { offset: 2048 * 512, len: 4096 });
        assert_eq!(p.extents[1], Extent::Zero { len: 2048 });
    }

    #[test]
    fn rejects_garbage() {
        assert!(parse(&[0; 200]).is_err());
        assert!(parse(&sample()[..190]).is_err());
    }
}
