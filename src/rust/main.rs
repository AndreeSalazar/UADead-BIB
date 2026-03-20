// ============================================================
// UADead-BIB Compiler CLI v1.0
// Ada + C Native Compiler — Sin GCC, Sin GNAT, Sin LLVM
// 100% Self-Sufficient — Sin runtime Ada externo
// ============================================================

use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        println!("UADead-BIB v1.0 — Ada + C Compiler");
        println!("Sin GNAT. Sin GCC. Sin LLVM. Solo UADead-BIB. 💀🦈🇵🇪");
        println!();
        println!("Usage:");
        println!("  uadb ada <file.adb>          Compile Ada source");
        println!("  uadb cc  <file.c>            Compile C source");
        println!("  uadb --test-lexer <file.adb>  Test Ada lexer");
        std::process::exit(1);
    }

    let command = &args[1];

    match command.as_str() {
        "ada" => {
            if args.len() < 3 {
                eprintln!("❌ Error: Missing Ada source file");
                eprintln!("   Usage: uadb ada <file.adb>");
                std::process::exit(1);
            }
            println!("🔧 Compiling Ada: {}", args[2]);
            // TODO: Wire up full Ada pipeline
            let source = std::fs::read_to_string(&args[2]).unwrap_or_else(|e| {
                eprintln!("❌ Cannot read {}: {}", args[2], e);
                std::process::exit(1);
            });
            let mut lexer = uadead_bib::frontend::ada::ada_lexer::AdaLexer::new(&source);
            let (tokens, lines) = lexer.tokenize();
            println!("✅ Lexer: {} tokens generated", tokens.len());
            for (i, tok) in tokens.iter().enumerate().take(20) {
                let line = if i < lines.len() { lines[i] } else { 0 };
                println!("  L{:>4}: {:?}", line, tok);
            }
        }

        "--test-lexer" => {
            if args.len() < 3 {
                eprintln!("Usage: uadb --test-lexer <file.adb>");
                std::process::exit(1);
            }
            let source = std::fs::read_to_string(&args[2]).unwrap();
            let mut lexer = uadead_bib::frontend::ada::ada_lexer::AdaLexer::new(&source);
            loop {
                let t = lexer.next_token();
                println!("line: {} token: {:?}", lexer.line, t);
                if t == uadead_bib::frontend::ada::ada_lexer::AdaToken::Eof {
                    break;
                }
            }
        }

        other => {
            eprintln!("❌ Unknown command: {}", other);
            eprintln!("   Use: uadb ada | uadb cc");
            std::process::exit(1);
        }
    }
}
