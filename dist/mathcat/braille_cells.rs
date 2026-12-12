// Count braille cells per braille code for a corpus of MathML expressions.
//
// Input:  a UTF-8 text file, one expression per line: "<id>\t<mathml>" (the MathML must not contain tabs or newlines).
// Output: one line per expression and code on stdout: "<id>\t<code>\t<cells>\t<braille>".
//         cells = number of Unicode scalar values in MathCAT's braille string, i.e. one cell per character for the
//         8-dot text codes (ASCIIMath, LaTeX, ELSE) and one cell per braille pattern (incl. U+2800) for Nemeth/UEB.
//         On an error the line is "<id>\t<code>\tERROR\t<message>".
//
// Usage:  cargo run --release --example braille_cells -- <Rules dir> <input.tsv> [codes] [language] > cells.tsv
//         codes defaults to "Nemeth,UEB,LaTeX,ASCIIMath,ELSE", language to "en" (ELSE does not depend on it)
use libmathcat::interface::*;
use std::io::{BufRead, BufReader, BufWriter, Write};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        eprintln!("usage: braille_cells <Rules dir> <input.tsv> [codes] [language]");
        std::process::exit(2);
    }
    let codes: Vec<String> = args.get(3).map(|s| s.as_str()).unwrap_or("Nemeth,UEB,LaTeX,ASCIIMath,ELSE")
        .split(',').map(|s| s.trim().to_string()).collect();
    set_rules_dir(&args[1]).expect("set_rules_dir failed");
    set_preference("Language", args.get(4).map(|s| s.as_str()).unwrap_or("en")).unwrap();
    eprintln!("MathCAT {} codes {:?}", get_version(), codes);

    let input = BufReader::new(std::fs::File::open(&args[2]).expect("cannot open input"));
    let mut out = BufWriter::new(std::io::stdout().lock());
    for (n, line) in input.lines().enumerate() {
        let line = line.expect("read error");
        if line.trim().is_empty() { continue; }
        let (id, mathml) = match line.split_once('\t') {
            Some(pair) => pair,
            None => { eprintln!("line {}: no tab, skipped", n + 1); continue; }
        };
        for code in &codes {
            let result = set_preference("BrailleCode", code)
                .and_then(|_| set_mathml(mathml))
                .and_then(|_| get_braille(""));
            match result {
                Ok(braille) => writeln!(out, "{}\t{}\t{}\t{}", id, code, braille.chars().count(), braille),
                Err(e) => writeln!(out, "{}\t{}\tERROR\t{}", id, code, errors_to_string(&e).replace(['\t', '\n'], " ")),
            }.expect("write error");
        }
    }
}
