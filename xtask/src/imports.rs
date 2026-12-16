//! Las DLL que importa un `.exe` de Windows, leídas de su tabla de imports (PE).

fn u16_en(b: &[u8], o: usize) -> Option<u16> {
    Some(u16::from_le_bytes(b.get(o..o + 2)?.try_into().ok()?))
}

fn u32_en(b: &[u8], o: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(o..o + 4)?.try_into().ok()?))
}

pub fn dlls(b: &[u8]) -> Result<Vec<String>, String> {
    let malo = || "no es un ejecutable PE válido".to_owned();
    let pe = u32_en(b, 0x3C).ok_or_else(malo)? as usize;
    if u32_en(b, pe) != Some(0x4550) {
        return Err(malo());
    }
    let opt = pe + 24;
    let dirs = if u16_en(b, opt) == Some(0x20B) { opt + 112 } else { opt + 96 };
    let import = u32_en(b, dirs + 8).ok_or_else(malo)?;
    let secciones = opt + u16_en(b, pe + 20).ok_or_else(malo)? as usize;
    let n = u16_en(b, pe + 6).ok_or_else(malo)? as usize;
    let offset = |rva: u32| -> Option<usize> {
        (0..n).find_map(|i| {
            let s = secciones + 40 * i;
            let (va, tam) = (u32_en(b, s + 12)?, u32_en(b, s + 8)?.max(u32_en(b, s + 16)?));
            let crudo = u32_en(b, s + 20)?;
            (rva >= va && rva < va + tam).then_some((rva - va + crudo) as usize)
        })
    };
    let mut d = offset(import).ok_or_else(malo)?;
    let mut nombres = Vec::new();
    while let Some(nombre) = u32_en(b, d + 12).filter(|&r| r != 0) {
        let o = offset(nombre).ok_or_else(malo)?;
        let fin = b[o..].iter().position(|&c| c == 0).ok_or_else(malo)?;
        nombres.push(String::from_utf8_lossy(&b[o..o + fin]).into_owned());
        d += 20;
    }
    Ok(nombres)
}

/// Las que delatan el runtime de C de Visual Studio fuera del `.exe`.
pub fn del_runtime(dlls: &[String]) -> Vec<&String> {
    dlls.iter()
        .filter(|d| {
            let d = d.to_ascii_lowercase();
            d.starts_with("vcruntime") || d.starts_with("msvcp") || d.starts_with("api-ms-win-crt-")
        })
        .collect()
}

#[cfg(test)]
mod pruebas {
    #[test]
    fn reconoce_el_runtime_de_c() {
        let v = ["KERNEL32.dll", "VCRUNTIME140.dll", "api-ms-win-crt-heap-l1-1-0.dll", "USER32.dll"].map(String::from);
        assert_eq!(super::del_runtime(&v).len(), 2);
        assert!(super::dlls(b"no es un exe").is_err());
    }
}
