//! Rewrite a PE32 DLL's export ordinal assignment to the oracle order.
//!
//! cargo-xwin/lld-link assign export ordinals alphabetically (the
//! rustc-generated .def has no ordinals). The Microsoft dplayx.dll
//! oracle order (EV-015) is:
//!
//!   1 DirectPlayCreate        7 DllGetClassObject
//!   2 DirectPlayEnumerateA    8 DllRegisterServer
//!   3 DirectPlayEnumerateW    9 DirectPlayEnumerate
//!   4 DirectPlayLobbyCreateA 10 DllUnregisterServer
//!   5 DirectPlayLobbyCreateW 11 gdwDPlaySPRefCount (DATA)
//!   6 DllCanUnloadNow
//!
//! This tool patches only the export directory arrays in-place:
//! Functions[] is rewritten in oracle order and NameOrdinals[] remapped
//! so each (alphabetically sorted) name points at its oracle position.
//! Base is set to 1. Run after linking; verify with `--check` (or
//! llvm-readobj) afterwards.
//!
//! Rust port of the former Python build script (EV-029): the repo is
//! 100% Rust, including build tooling. Single file, no dependencies:
//!   rustc --edition 2024 -O scripts/build/fix-export-ordinals.rs -o fix-export-ordinals
//!   ./fix-export-ordinals <dll>            # patch in place
//!   ./fix-export-ordinals --check <dll>    # verify oracle order, no write

use std::collections::BTreeMap;
use std::process::ExitCode;

const ORACLE_ORDER: [&str; 11] = [
    "DirectPlayCreate",
    "DirectPlayEnumerateA",
    "DirectPlayEnumerateW",
    "DirectPlayLobbyCreateA",
    "DirectPlayLobbyCreateW",
    "DllCanUnloadNow",
    "DllGetClassObject",
    "DllRegisterServer",
    "DirectPlayEnumerate",
    "DllUnregisterServer",
    "gdwDPlaySPRefCount",
];

type R<T> = Result<T, String>;

fn u16le(d: &[u8], off: usize) -> R<u16> {
    let b = d
        .get(off..off + 2)
        .ok_or_else(|| format!("u16 read out of bounds at {off:#x}"))?;
    Ok(u16::from_le_bytes([b[0], b[1]]))
}

fn u32le(d: &[u8], off: usize) -> R<u32> {
    let b = d
        .get(off..off + 4)
        .ok_or_else(|| format!("u32 read out of bounds at {off:#x}"))?;
    Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

fn put_u16(d: &mut [u8], off: usize, v: u16) -> R<()> {
    let b = d
        .get_mut(off..off + 2)
        .ok_or_else(|| format!("u16 write out of bounds at {off:#x}"))?;
    b.copy_from_slice(&v.to_le_bytes());
    Ok(())
}

fn put_u32(d: &mut [u8], off: usize, v: u32) -> R<()> {
    let b = d
        .get_mut(off..off + 4)
        .ok_or_else(|| format!("u32 write out of bounds at {off:#x}"))?;
    b.copy_from_slice(&v.to_le_bytes());
    Ok(())
}

struct ExportDir {
    base: u32,
    n_funcs: u32,
    n_names: u32,
    addr_funcs: u32,
    addr_names: u32,
    addr_ordinals: u32,
    exp_off: usize,
}

struct Pe {
    sections: Vec<(u32, u32, u32)>, // (vaddr, span, raw_ptr)
    exp: ExportDir,
}

fn parse_pe(d: &[u8]) -> R<Pe> {
    if d.len() < 0x40 || &d[0..2] != b"MZ" {
        return Err("not a PE file".into());
    }
    let pe_off = u32le(d, 0x3C)? as usize;
    if d.get(pe_off..pe_off + 4) != Some(b"PE\0\0") {
        return Err("no PE signature".into());
    }
    let num_sections = u16le(d, pe_off + 6)? as usize;
    let opt_size = u16le(d, pe_off + 20)? as usize;
    let opt_off = pe_off + 24;
    let magic = u16le(d, opt_off)?;
    if magic != 0x10B {
        return Err(format!("expected PE32 optional header, got {magic:#x}"));
    }
    // Data directory 0 (export table) at opt header + 96 for PE32.
    let exp_rva = u32le(d, opt_off + 96)?;
    let sec_off = opt_off + opt_size;
    let mut sections = Vec::new();
    for i in 0..num_sections {
        let base = sec_off + i * 40;
        let vsize = u32le(d, base + 8)?;
        let vaddr = u32le(d, base + 12)?;
        let raw_size = u32le(d, base + 16)?;
        let raw_ptr = u32le(d, base + 20)?;
        sections.push((vaddr, vsize.max(raw_size), raw_ptr));
    }
    let pe = Pe {
        sections,
        exp: ExportDir {
            base: 0,
            n_funcs: 0,
            n_names: 0,
            addr_funcs: 0,
            addr_names: 0,
            addr_ordinals: 0,
            exp_off: 0,
        },
    };
    let exp_off = rva_to_off(&pe, exp_rva)?;
    let mut pe = pe;
    pe.exp.exp_off = exp_off;
    pe.exp.base = u32le(d, exp_off + 16)?;
    pe.exp.n_funcs = u32le(d, exp_off + 20)?;
    pe.exp.n_names = u32le(d, exp_off + 24)?;
    pe.exp.addr_funcs = u32le(d, exp_off + 28)?;
    pe.exp.addr_names = u32le(d, exp_off + 32)?;
    pe.exp.addr_ordinals = u32le(d, exp_off + 36)?;
    Ok(pe)
}

fn rva_to_off(pe: &Pe, rva: u32) -> R<usize> {
    for &(vaddr, span, raw_ptr) in &pe.sections {
        if rva >= vaddr && rva < vaddr.wrapping_add(span) {
            return Ok((raw_ptr + (rva - vaddr)) as usize);
        }
    }
    Err(format!("RVA {rva:#x} not in any section"))
}

fn read_names(d: &[u8], pe: &Pe) -> R<Vec<String>> {
    let names_off = rva_to_off(pe, pe.exp.addr_names)?;
    let mut names = Vec::new();
    for i in 0..pe.exp.n_names as usize {
        let name_rva = u32le(d, names_off + i * 4)?;
        let off = rva_to_off(pe, name_rva)?;
        let end = d[off..]
            .iter()
            .position(|&b| b == 0)
            .map(|p| off + p)
            .ok_or("unterminated export name")?;
        names.push(
            std::str::from_utf8(&d[off..end])
                .map_err(|_| "export name is not valid UTF-8")?
                .to_string(),
        );
    }
    Ok(names)
}

fn run(path: &str, check_only: bool) -> R<()> {
    let mut data = std::fs::read(path).map_err(|e| format!("read {path}: {e}"))?;
    let pe = parse_pe(&data)?;
    if pe.exp.n_funcs != pe.exp.n_names || pe.exp.n_funcs as usize != ORACLE_ORDER.len() {
        return Err(format!(
            "unexpected export counts: n_funcs={} n_names={} (expected {})",
            pe.exp.n_funcs,
            pe.exp.n_names,
            ORACLE_ORDER.len()
        ));
    }
    let names = read_names(&data, &pe)?;
    let funcs_off = rva_to_off(&pe, pe.exp.addr_funcs)?;
    let ords_off = rva_to_off(&pe, pe.exp.addr_ordinals)?;

    let mut rva_by_name: BTreeMap<&str, u32> = BTreeMap::new();
    for (i, name) in names.iter().enumerate() {
        let idx = u16le(&data, ords_off + i * 2)? as usize;
        rva_by_name.insert(name.as_str(), u32le(&data, funcs_off + idx * 4)?);
    }
    if rva_by_name.len() != ORACLE_ORDER.len()
        || ORACLE_ORDER.iter().any(|n| !rva_by_name.contains_key(n))
    {
        return Err("export name set does not match oracle order set".into());
    }

    println!("before: base={}", pe.exp.base);
    for (i, name) in names.iter().enumerate() {
        let idx = u16le(&data, ords_off + i * 2)?;
        println!("  ordinal {:2} {name}", pe.exp.base + idx as u32);
    }

    if check_only {
        let mut by_ordinal: Vec<(u32, &str)> = names
            .iter()
            .enumerate()
            .map(|(i, n)| {
                (
                    pe.exp.base + u16le(&data, ords_off + i * 2).unwrap_or(u16::MAX) as u32,
                    n.as_str(),
                )
            })
            .collect();
        by_ordinal.sort();
        let expected: Vec<(u32, &str)> = ORACLE_ORDER
            .iter()
            .enumerate()
            .map(|(i, n)| (i as u32 + 1, *n))
            .collect();
        if pe.exp.base != 1 || by_ordinal != expected {
            return Err(format!(
                "EXPORT CHECK FAILED: base={} order={by_ordinal:?}",
                pe.exp.base
            ));
        }
        println!("EXPORTS_OK oracle ordinal order verified");
        return Ok(());
    }

    put_u32(&mut data, pe.exp.exp_off + 16, 1)?; // Base = 1
    for (pos, name) in ORACLE_ORDER.iter().enumerate() {
        put_u32(&mut data, funcs_off + pos * 4, rva_by_name[name])?;
    }
    for (i, name) in names.iter().enumerate() {
        let pos = ORACLE_ORDER
            .iter()
            .position(|n| n == name)
            .ok_or("name not in oracle order")?;
        put_u16(&mut data, ords_off + i * 2, pos as u16)?;
    }
    std::fs::write(path, &data).map_err(|e| format!("write {path}: {e}"))?;
    println!("patched {path}: base=1, oracle ordinal order applied");
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (check_only, path) = match args.as_slice() {
        [p] => (false, p.clone()),
        [f, p] if f == "--check" => (true, p.clone()),
        _ => {
            eprintln!("usage: fix-export-ordinals [--check] <dll>");
            return ExitCode::from(2);
        }
    };
    match run(&path, check_only) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
