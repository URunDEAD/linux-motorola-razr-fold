//! Checks that prebuilt kernel modules would load on a rebuilt kernel.
//!
//! For every module it compares each imported symbol's recorded CRC with the CRC of whoever
//! provides that symbol: the kernel (Module.symvers) or another module in the set.
//! Exit code: 0 all match, 1 problems found, 2 bad input.

use object::{Object, ObjectSection, ObjectSymbol};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::{env, fs, process};

type Res<T> = Result<T, String>;

#[derive(Default)]
struct Module {
    name: String,
    imports: BTreeMap<String, u32>,
    undefined: BTreeSet<String>,
    exports: BTreeMap<String, u32>,
}

#[derive(Default, Debug, PartialEq)]
struct Report {
    checked: usize,
    mismatched: BTreeMap<String, Vec<String>>,
    missing: BTreeMap<String, Vec<String>>,
    unversioned: Vec<String>,
}

impl Report {
    fn ok(&self) -> bool {
        self.checked > 0
            && self.mismatched.is_empty()
            && self.missing.is_empty()
            && self.unversioned.is_empty()
    }
}

/// Returns (vmlinux exports, exports of modules built with the kernel).
fn parse_symvers(text: &str) -> Res<(HashMap<String, u32>, HashMap<String, u32>)> {
    let (mut core, mut mods) = (HashMap::new(), HashMap::new());
    for (i, line) in text.lines().enumerate().filter(|(_, l)| !l.is_empty()) {
        let mut f = line.split('\t');
        let parsed = (|| {
            let crc = u32::from_str_radix(f.next()?.trim_start_matches("0x"), 16).ok()?;
            Some((crc, f.next()?.to_string(), f.next()?))
        })();
        let (crc, sym, owner) = parsed.ok_or(format!("symvers line {}: bad format", i + 1))?;
        if owner == "vmlinux" { core.insert(sym, crc) } else { mods.insert(sym, crc) };
    }
    Ok((core, mods))
}

fn cstr(bytes: &[u8]) -> String {
    let end = bytes.iter().position(|b| *b == 0).unwrap_or(bytes.len());
    String::from_utf8_lossy(&bytes[..end]).into_owned()
}

fn u32le(b: &[u8]) -> u32 {
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}

/// Classic `__versions`: 64-byte records, u64 CRC then a NUL-padded name.
fn classic_versions(data: &[u8]) -> Res<BTreeMap<String, u32>> {
    if data.len() % 64 != 0 {
        return Err("__versions size is not a multiple of 64".into());
    }
    Ok(data.chunks_exact(64).map(|r| (cstr(&r[8..]), u32le(r))).filter(|(n, _)| !n.is_empty()).collect())
}

/// Extended modversions: parallel CRC array and NUL-separated names.
fn extended_versions(crcs: &[u8], names: &[u8]) -> Res<BTreeMap<String, u32>> {
    let names: Vec<_> = names.split(|b| *b == 0).filter(|n| !n.is_empty()).collect();
    if crcs.len() != names.len() * 4 {
        return Err(format!("extended versions: {} CRC bytes for {} names", crcs.len(), names.len()));
    }
    Ok(names.iter().zip(crcs.chunks_exact(4)).map(|(n, c)| (cstr(n), u32le(c))).collect())
}

fn parse_module(path: &Path) -> Res<Module> {
    let bytes = fs::read(path).map_err(|e| e.to_string())?;
    let elf = object::File::parse(&*bytes).map_err(|e| e.to_string())?;
    if !elf.is_little_endian() {
        return Err("big-endian modules are not supported".into());
    }
    let section = |n: &str| elf.section_by_name(n).and_then(|s| s.data().ok()).unwrap_or(&[]);
    let mut m = Module {
        name: path.file_name().unwrap_or_default().to_string_lossy().into_owned(),
        imports: classic_versions(section("__versions"))?,
        ..Default::default()
    };
    m.imports.extend(extended_versions(section("__version_ext_crcs"), section("__version_ext_names"))?);
    for s in elf.symbols() {
        let name = s.name().unwrap_or_default();
        if s.is_undefined() && !s.is_weak() && !name.is_empty() {
            m.undefined.insert(name.to_string());
        } else if let Some(sym) = name.strip_prefix("__crc_") {
            let Some(idx) = s.section_index() else { continue };
            let sec = elf.section_by_index(idx).map_err(|e| e.to_string())?;
            let data = sec.data().map_err(|e| e.to_string())?;
            let off = (s.address() - sec.address()) as usize;
            let raw = data.get(off..off + 4).ok_or(format!("CRC of {sym} is out of range"))?;
            m.exports.insert(sym.to_string(), u32le(raw));
        }
    }
    Ok(m)
}

fn check(core: &HashMap<String, u32>, built: &HashMap<String, u32>, modules: &[Module]) -> Report {
    let shipped: HashMap<&str, u32> =
        modules.iter().flat_map(|m| m.exports.iter().map(|(s, c)| (s.as_str(), *c))).collect();
    let find = |s: &str| core.get(s).or_else(|| shipped.get(s)).or_else(|| built.get(s)).copied();
    let mut r = Report::default();
    for m in modules {
        let who = |v: &mut BTreeMap<String, Vec<String>>, s: &str| {
            v.entry(s.to_string()).or_default().push(m.name.clone())
        };
        if m.imports.is_empty() && !m.undefined.is_empty() {
            r.unversioned.push(m.name.clone());
        }
        for (sym, crc) in &m.imports {
            r.checked += 1;
            match find(sym) {
                None => who(&mut r.missing, sym),
                Some(c) if c != *crc => who(&mut r.mismatched, sym),
                Some(_) => {}
            }
        }
        for sym in m.undefined.iter().filter(|s| !m.imports.contains_key(*s)) {
            if find(sym).is_none() {
                who(&mut r.missing, sym);
            }
        }
    }
    r
}

fn collect(path: &Path, out: &mut Vec<PathBuf>) -> Res<()> {
    let err = |e: std::io::Error| format!("{}: {e}", path.display());
    if fs::metadata(path).map_err(err)?.is_dir() {
        for entry in fs::read_dir(path).map_err(err)? {
            collect(&entry.map_err(err)?.path(), out)?;
        }
    } else if path.extension().is_some_and(|e| e == "ko") {
        out.push(path.to_path_buf());
    }
    Ok(())
}

fn run() -> Res<bool> {
    let args: Vec<String> = env::args().skip(1).collect();
    let [symvers, dirs @ ..] = args.as_slice() else { return Err("no arguments".into()) };
    if dirs.is_empty() {
        return Err("usage: kmicheck <Module.symvers> <module or directory>...".into());
    }
    let text = fs::read_to_string(symvers).map_err(|e| format!("{symvers}: {e}"))?;
    let (core, built) = parse_symvers(&text)?;
    let mut paths = Vec::new();
    for d in dirs {
        collect(Path::new(d), &mut paths)?;
    }
    paths.sort();
    let modules = paths
        .iter()
        .map(|p| parse_module(p).map_err(|e| format!("{}: {e}", p.display())))
        .collect::<Res<Vec<_>>>()?;
    let r = check(&core, &built, &modules);
    for (title, set) in [("CRC MISMATCH", &r.mismatched), ("MISSING", &r.missing)] {
        for (sym, users) in set {
            println!("{title} {sym}: {} module(s), e.g. {}", users.len(), users[0]);
        }
    }
    for m in &r.unversioned {
        println!("NO VERSION DATA {m}");
    }
    println!(
        "{} modules, {} imports checked: {} mismatched, {} missing, {} without version data",
        modules.len(), r.checked, r.mismatched.len(), r.missing.len(), r.unversioned.len()
    );
    Ok(r.ok())
}

fn main() {
    match run() {
        Ok(true) => println!("PASS"),
        Ok(false) => { println!("FAIL"); process::exit(1) }
        Err(e) => { eprintln!("kmicheck: {e}"); process::exit(2) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn module(name: &str, imports: &[(&str, u32)], exports: &[(&str, u32)]) -> Module {
        let map = |l: &[(&str, u32)]| l.iter().map(|(s, c)| (s.to_string(), *c)).collect();
        Module { name: name.into(), imports: map(imports), exports: map(exports), ..Default::default() }
    }

    #[test]
    fn symvers_splits_core_and_modules() {
        let (core, mods) = parse_symvers("0x0000000a\tkfree\tvmlinux\tEXPORT_SYMBOL\t\n0xb\tbt\tnet/bt\tEXPORT_SYMBOL\t\n").unwrap();
        assert_eq!((core["kfree"], mods["bt"]), (10, 11));
        assert!(parse_symvers("garbage").is_err());
    }

    #[test]
    fn version_tables() {
        let mut rec = vec![0u8; 64];
        rec[..4].copy_from_slice(&0xdeadbeefu32.to_le_bytes());
        rec[8..13].copy_from_slice(b"kfree");
        assert_eq!(classic_versions(&rec).unwrap()["kfree"], 0xdeadbeef);
        assert!(classic_versions(&rec[..63]).is_err());
        assert_eq!(extended_versions(&[1, 0, 0, 0, 2, 0, 0, 0], b"a\0b\0").unwrap()["b"], 2);
        assert!(extended_versions(&[1, 0, 0, 0], b"a\0b\0").is_err());
    }

    #[test]
    fn match_mismatch_and_missing() {
        let core = HashMap::from([("kfree".to_string(), 1)]);
        let good = [module("a.ko", &[("kfree", 1), ("b_fn", 7)], &[]), module("b.ko", &[("kfree", 1)], &[("b_fn", 7)])];
        assert!(check(&core, &HashMap::new(), &good).ok());
        let r = check(&core, &HashMap::new(), &[module("a.ko", &[("kfree", 2), ("gone", 3)], &[])]);
        assert_eq!((r.mismatched.len(), r.missing.len()), (1, 1));
        assert!(!r.ok());
    }

    #[test]
    fn nothing_checked_is_not_a_pass() {
        assert!(!check(&HashMap::new(), &HashMap::new(), &[]).ok());
    }
}
