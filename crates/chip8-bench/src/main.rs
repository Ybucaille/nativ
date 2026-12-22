//! `chip8-bench <dossier-de-cas> [--verbose]`
//!
//! Sans `--verbose` (mode patcheur) : n'affiche que le nom du cas et le champ en échec,
//! jamais la valeur attendue. Avec `--verbose` (mode validateur) : valeurs attendues et obtenues.
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let Some(dir) = args.next() else {
        eprintln!("usage : chip8-bench <dossier-de-cas> [--verbose]");
        return ExitCode::from(2);
    };
    let verbose = args.any(|a| a == "--verbose");
    let mut files: Vec<_> = match std::fs::read_dir(&dir) {
        Ok(d) => d.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "case")).collect(),
        Err(e) => {
            eprintln!("{dir} : {e}");
            return ExitCode::from(2);
        }
    };
    files.sort();
    let (mut pass, mut fail) = (0, 0);
    for f in files {
        let text = match std::fs::read_to_string(&f) {
            Ok(t) => t,
            Err(e) => {
                eprintln!("{} : {e}", f.display());
                return ExitCode::from(2);
            }
        };
        match chip8_bench::parse(&text) {
            Err(e) => {
                println!("INVALIDE {} : {e}", f.display());
                fail += 1;
            }
            Ok(case) => {
                let fs = chip8_bench::run(&case);
                if fs.is_empty() {
                    pass += 1;
                    println!("PASS {}", case.name);
                } else {
                    fail += 1;
                    for x in fs {
                        if verbose {
                            println!("FAIL {} : {} attendu {:x} obtenu {:?}", case.name, x.field, x.expected, x.got);
                        } else {
                            println!("FAIL {} : {}", case.name, x.field);
                        }
                    }
                }
            }
        }
    }
    println!("{pass} réussis, {fail} échoués");
    if fail == 0 { ExitCode::SUCCESS } else { ExitCode::from(1) }
}
