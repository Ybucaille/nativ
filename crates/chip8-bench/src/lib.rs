//! Banc d'essai : lit des cas de test texte et les joue contre `chip8-ref`.
//!
//! Format d'un fichier `.case` (un cas par fichier) :
//! ```text
//! name: add_carry
//! rom: 60FF 6102 8014
//! steps: 3
//! key: 5            # optionnel, touche maintenue pendant tout le cas
//! expect: v0=01 vf=01 i=0300 pc=0206 dt=00 st=00 pixels=0
//! expect: mem[0300]=02
//! ```
//! Les lignes `expect` s'additionnent. Champs : v0..vf, i, pc, sp, dt, st,
//! pixels (nombre de pixels allumés), mem[adresse]. Valeurs en hexadécimal,
//! sauf `pixels` en décimal. `steps: N` exécute N instructions ; une erreur
//! d'exécution fait échouer le cas (champ `run`).

use chip8_ref::Chip8;

#[derive(Debug)]
pub struct Case {
    pub name: String,
    pub rom: Vec<u8>,
    pub steps: usize,
    pub key: Option<usize>,
    pub expect: Vec<(String, u32)>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Failure {
    pub field: String,
    pub expected: u32,
    pub got: Option<u32>,
}

pub fn parse(text: &str) -> Result<Case, String> {
    let mut c = Case { name: String::new(), rom: vec![], steps: 0, key: None, expect: vec![] };
    for (n, raw) in text.lines().enumerate() {
        let line = raw.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let err = |m: &str| format!("ligne {} : {m}", n + 1);
        let (k, v) = line.split_once(':').ok_or_else(|| err("« clé: valeur » attendu"))?;
        let v = v.trim();
        match k.trim() {
            "name" => c.name = v.to_owned(),
            "rom" => {
                let hex: String = v.split_whitespace().collect();
                if hex.len() % 2 != 0 {
                    return Err(err("nombre impair de chiffres hexa"));
                }
                for i in (0..hex.len()).step_by(2) {
                    c.rom.push(u8::from_str_radix(&hex[i..i + 2], 16).map_err(|_| err("hexa invalide"))?);
                }
            }
            "steps" => c.steps = v.parse().map_err(|_| err("steps invalide"))?,
            "key" => c.key = Some(usize::from_str_radix(v, 16).map_err(|_| err("touche invalide"))?),
            "expect" => {
                for item in v.split_whitespace() {
                    let (f, val) = item.split_once('=').ok_or_else(|| err("champ=valeur attendu"))?;
                    let num = if f == "pixels" { val.parse() } else { u32::from_str_radix(val, 16) }
                        .map_err(|_| err("valeur invalide"))?;
                    c.expect.push((f.to_owned(), num));
                }
            }
            _ => return Err(err("clé inconnue")),
        }
    }
    if c.name.is_empty() {
        return Err("name manquant".into());
    }
    Ok(c)
}

fn read(c: &Chip8, field: &str) -> Option<u32> {
    if let Some(r) = field.strip_prefix('v') {
        let i = usize::from_str_radix(r, 16).ok().filter(|&i| i < 16)?;
        return Some(c.v[i] as u32);
    }
    if let Some(a) = field.strip_prefix("mem[").and_then(|s| s.strip_suffix(']')) {
        let a = usize::from_str_radix(a, 16).ok().filter(|&a| a < 4096)?;
        return Some(c.mem[a] as u32);
    }
    match field {
        "i" => Some(c.i as u32),
        "pc" => Some(c.pc as u32),
        "sp" => Some(c.sp as u32),
        "dt" => Some(c.dt as u32),
        "st" => Some(c.st as u32),
        "pixels" => Some(c.fb.iter().filter(|&&p| p).count() as u32),
        _ => None,
    }
}

/// Joue un cas ; renvoie les écarts (vide = réussi).
pub fn run(case: &Case) -> Vec<Failure> {
    let mut m = match Chip8::new(&case.rom) {
        Ok(m) => m,
        Err(_) => return vec![Failure { field: "rom".into(), expected: 0, got: None }],
    };
    if let Some(k) = case.key {
        m.keys[k & 0xF] = true;
    }
    for _ in 0..case.steps {
        if m.step().is_err() {
            return vec![Failure { field: "run".into(), expected: 0, got: None }];
        }
    }
    case.expect
        .iter()
        .filter_map(|(f, e)| {
            let got = read(&m, f);
            (got != Some(*e)).then(|| Failure { field: f.clone(), expected: *e, got })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cas_reussi_et_echoue() {
        let ok = parse("name: a\nrom: 60FF 6102 8014\nsteps: 3\nexpect: v0=01 vf=01").unwrap();
        assert!(run(&ok).is_empty());
        let ko = parse("name: b\nrom: 60FF 6102 8014\nsteps: 3\nexpect: v0=02").unwrap();
        assert_eq!(run(&ko)[0].field, "v0");
    }

    #[test]
    fn opcode_inconnu_echoue() {
        let c = parse("name: c\nrom: 0000\nsteps: 1\nexpect: v0=00").unwrap();
        assert_eq!(run(&c)[0].field, "run");
    }

    #[test]
    fn syntaxe_invalide() {
        assert!(parse("rom: ZZ").is_err());
    }
}
