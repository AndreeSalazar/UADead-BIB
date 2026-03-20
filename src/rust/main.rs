// ============================================================
// UADead-BIB Compiler CLI v1.0
// Ada + C Native Compiler — Sin GCC, Sin GNAT, Sin LLVM
// 100% Self-Sufficient — Sin runtime Ada externo
// ============================================================

use std::env;

fn compile_ada(filename: &str) {
    println!("🔧 Compiling Ada: {}", filename);
    let source = std::fs::read_to_string(filename).unwrap_or_else(|e| {
        eprintln!("❌ Cannot read {}: {}", filename, e);
        std::process::exit(1);
    });
    
    // Full Ada pipeline: Lexer → Parser → IR
    let mut lexer = uadead_bib::frontend::ada::ada_lexer::AdaLexer::new(&source);
    let (tokens, lines) = lexer.tokenize();
    println!("✅ Lexer: {} tokens", tokens.len());
    
    let mut parser = uadead_bib::frontend::ada::ada_parser::AdaParser::new(tokens, lines);
    match parser.parse_compilation_unit() {
        Ok(unit) => {
            println!("✅ Parser: {} top-level items", unit.unit.len());
            
            // Convert to IR
            let mut converter = uadead_bib::frontend::ada::ada_to_ir::AdaToIR::new();
            match converter.convert(&unit) {
                Ok(program) => {
                    println!("✅ IR: {} functions, {} structs", 
                        program.functions.len(), 
                        program.structs.len());
                    
                    // Show function names
                    for func in &program.functions {
                        println!("   📦 {}", func.name);
                    }
                }
                Err(e) => {
                    eprintln!("❌ IR conversion error: {}", e);
                    std::process::exit(1);
                }
            }
        }
        Err(e) => {
            eprintln!("❌ Parse error: {}", e);
            std::process::exit(1);
        }
    }
}

fn compile_c(filename: &str) {
    println!("🔧 Compiling C: {}", filename);
    let source = std::fs::read_to_string(filename).unwrap_or_else(|e| {
        eprintln!("❌ Cannot read {}: {}", filename, e);
        std::process::exit(1);
    });
    
    // Full C pipeline: Preprocessor → Lexer → Parser → IR
    match uadead_bib::frontend::c::compile_c_to_program(&source) {
        Ok(program) => {
            println!("✅ Compiled: {} functions, {} structs", 
                program.functions.len(), 
                program.structs.len());
            
            // Show function names
            for func in &program.functions {
                println!("   📦 {}", func.name);
            }
        }
        Err(e) => {
            eprintln!("❌ Compilation error: {}", e);
            std::process::exit(1);
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        println!("UADead-BIB v1.0 — Ada + C Compiler");
        println!("Sin GNAT. Sin GCC. Sin LLVM. Solo UADead-BIB. 💀🦈🇵🇪");
        println!();
        println!("Usage:");
        println!("  uadb ada <file.ada>          Compile Ada source (.ada, .adb, .ads)");
        println!("  uadb cc  <file.c>            Compile C source");
        println!("  uadb <file.ada>              Auto-detect and compile");
        println!("  uadb <file.c>                Auto-detect and compile");
        println!("  uadb --test-lexer <file>     Test Ada lexer");
        std::process::exit(1);
    }

    let command = &args[1];

    // Auto-detect by file extension
    if command.ends_with(".ada") || command.ends_with(".adb") || command.ends_with(".ads") {
        compile_ada(command);
        return;
    }
    if command.ends_with(".c") || command.ends_with(".h") {
        compile_c(command);
        return;
    }

    match command.as_str() {
        "ada" => {
            if args.len() < 3 {
                eprintln!("❌ Error: Missing Ada source file");
                eprintln!("   Usage: uadb ada <file.ada>");
                std::process::exit(1);
            }
            compile_ada(&args[2]);
        }

        "cc" => {
            if args.len() < 3 {
                eprintln!("❌ Error: Missing C source file");
                eprintln!("   Usage: uadb cc <file.c>");
                std::process::exit(1);
            }
            compile_c(&args[2]);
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
