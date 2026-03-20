// ============================================================
//
// ██╗   ██╗ █████╗ ██████╗ ███████╗ █████╗ ██████╗
// ██║   ██║██╔══██╗██╔══██╗██╔════╝██╔══██╗██╔══██╗
// ██║   ██║███████║██║  ██║█████╗  ███████║██║  ██║
// ██║   ██║██╔══██║██║  ██║██╔══╝  ██╔══██║██║  ██║
// ╚██████╔╝██║  ██║██████╔╝███████╗██║  ██║██████╔╝
//  ╚═════╝ ╚═╝  ╚═╝╚═════╝ ╚══════╝╚═╝  ╚═╝╚═════╝
//
// UADead-BIB Compiler v4.0 — Ada + C Native Compiler
// Sin GCC. Sin GNAT. Sin LLVM. 100% Self-Sufficient.
// UB NO EXISTE. Zero Tolerance. 💀🦈🇵🇪
//
// Pipeline: Source → Lexer → Parser → UB Detector → IR → ISA
// ============================================================

use std::env;
use std::time::Instant;

// ── ANSI Color Codes ──
const RESET: &str = "\x1b[0m";
const BOLD: &str = "\x1b[1m";
const DIM: &str = "\x1b[2m";
const RED: &str = "\x1b[31m";
const GREEN: &str = "\x1b[32m";
const YELLOW: &str = "\x1b[33m";
const BLUE: &str = "\x1b[34m";
const _MAGENTA: &str = "\x1b[35m";
const CYAN: &str = "\x1b[36m";
const WHITE: &str = "\x1b[37m";
const BG_RED: &str = "\x1b[41m";
const BG_GREEN: &str = "\x1b[42m";

fn print_banner() {
    println!("{CYAN}{BOLD}");
    println!("  ██╗   ██╗ █████╗ ██████╗ ███████╗ █████╗ ██████╗  ");
    println!("  ██║   ██║██╔══██╗██╔══██╗██╔════╝██╔══██╗██╔══██╗ ");
    println!("  ██║   ██║███████║██║  ██║█████╗  ███████║██║  ██║ ");
    println!("  ██║   ██║██╔══██║██║  ██║██╔══╝  ██╔══██║██║  ██║ ");
    println!("  ╚██████╔╝██║  ██║██████╔╝███████╗██║  ██║██████╔╝ ");
    println!("   ╚═════╝ ╚═╝  ╚═╝╚═════╝ ╚══════╝╚═╝  ╚═╝╚═════╝  ");
    println!("{RESET}");
    println!("  {BOLD}{WHITE}UADead-BIB Compiler v4.0{RESET} {DIM}— Ada + C Native Compiler{RESET}");
    println!("  {DIM}Sin GCC. Sin GNAT. Sin LLVM. 100% Self-Sufficient.{RESET}");
    println!("  {RED}{BOLD}💀 UB NO EXISTE{RESET} {DIM}— Zero Tolerance Mode{RESET}");
    println!();
}

fn print_phase(icon: &str, phase: &str, detail: &str) {
    println!("  {GREEN}{BOLD}{icon}{RESET} {WHITE}{BOLD}{phase}{RESET} {DIM}{detail}{RESET}");
}

fn print_ok(msg: &str) {
    println!("  {GREEN}✓{RESET} {msg}");
}

fn print_warn(msg: &str) {
    println!("  {YELLOW}⚠{RESET} {YELLOW}{msg}{RESET}");
}

fn print_error(msg: &str) {
    println!("  {RED}{BOLD}✗{RESET} {RED}{msg}{RESET}");
}

fn print_fatal(msg: &str) {
    eprintln!("  {BG_RED}{WHITE}{BOLD} FATAL {RESET} {RED}{BOLD}{msg}{RESET}");
}

fn print_section(title: &str) {
    println!();
    println!("  {BLUE}{BOLD}── {title} ──{RESET}");
}

fn print_result_ok(msg: &str) {
    println!();
    println!("  {BG_GREEN}{WHITE}{BOLD} OK {RESET} {GREEN}{BOLD}{msg}{RESET}");
}

fn compile_ada(filename: &str) {
    let start = Instant::now();
    
    print_section(&format!("Compiling Ada: {CYAN}{filename}{RESET}"));
    
    let source = std::fs::read_to_string(filename).unwrap_or_else(|e| {
        print_fatal(&format!("Cannot read {}: {}", filename, e));
        std::process::exit(1);
    });
    
    let lines_count = source.lines().count();
    
    // ── Phase 1: Lexer ──
    let t0 = Instant::now();
    let mut lexer = uadead_bib::frontend::ada::ada_lexer::AdaLexer::new(&source);
    let (tokens, lines) = lexer.tokenize();
    let t_lex = t0.elapsed();
    print_phase("⚡", "Lexer", &format!("{} tokens from {} lines ({:.1}ms)", 
        tokens.len(), lines_count, t_lex.as_secs_f64() * 1000.0));
    
    // ── Phase 2: Parser ──
    let t0 = Instant::now();
    let mut parser = uadead_bib::frontend::ada::ada_parser::AdaParser::new(tokens, lines);
    match parser.parse_compilation_unit() {
        Ok(unit) => {
            let t_parse = t0.elapsed();
            print_phase("🔍", "Parser", &format!("{} top-level items ({:.1}ms)", 
                unit.unit.len(), t_parse.as_secs_f64() * 1000.0));
            
            // ── Phase 3: UB Detector (ULTRA STRICT) ──
            let t0 = Instant::now();
            let mut ub_detector = uadead_bib::frontend::ada::ada_ub_detector::AdaUBDetector::new();
            let violations = ub_detector.analyze(&unit);
            let t_ub = t0.elapsed();
            
            let errors = violations.iter()
                .filter(|v| v.severity >= uadead_bib::frontend::ada::ada_ub_detector::AdaViolationSeverity::Error)
                .count();
            let warnings = violations.iter()
                .filter(|v| v.severity == uadead_bib::frontend::ada::ada_ub_detector::AdaViolationSeverity::Warning)
                .count();
            
            if violations.is_empty() {
                print_phase("🛡️", "UB Detector", &format!("CLEAN — 0 violations ({:.1}ms)", 
                    t_ub.as_secs_f64() * 1000.0));
            } else {
                print_phase("🛡️", "UB Detector", &format!("{} errors, {} warnings ({:.1}ms)", 
                    errors, warnings, t_ub.as_secs_f64() * 1000.0));
                
                // Print violations
                for v in &violations {
                    match v.severity {
                        uadead_bib::frontend::ada::ada_ub_detector::AdaViolationSeverity::Fatal => {
                            print_fatal(&format!("L{}: {}", v.line, v.message));
                        }
                        uadead_bib::frontend::ada::ada_ub_detector::AdaViolationSeverity::Error => {
                            print_error(&format!("L{}: {}", v.line, v.message));
                        }
                        uadead_bib::frontend::ada::ada_ub_detector::AdaViolationSeverity::Warning => {
                            print_warn(&format!("L{}: {}", v.line, v.message));
                        }
                        uadead_bib::frontend::ada::ada_ub_detector::AdaViolationSeverity::Info => {
                            print_ok(&format!("L{}: {}", v.line, v.message));
                        }
                    }
                    if let Some(ref suggestion) = v.suggestion {
                        println!("    {DIM}💡 {suggestion}{RESET}");
                    }
                }
            }
            
            // Block compilation if errors found
            if ub_detector.has_errors() {
                println!();
                print_fatal("COMPILATION REFUSED — Undefined Behavior detected");
                println!("  {RED}UADead-BIB does NOT compile code with UB.{RESET}");
                println!("  {DIM}Fix all errors above and try again.{RESET}");
                std::process::exit(1);
            }
            
            // ── Phase 4: IR Conversion ──
            let t0 = Instant::now();
            let mut converter = uadead_bib::frontend::ada::ada_to_ir::AdaToIR::new();
            match converter.convert(&unit) {
                Ok(program) => {
                    let t_ir = t0.elapsed();
                    print_phase("⚙️", "IR Gen", &format!("{} functions, {} structs ({:.1}ms)", 
                        program.functions.len(), program.structs.len(),
                        t_ir.as_secs_f64() * 1000.0));
                    
                    // Show function names
                    for func in &program.functions {
                        println!("    {CYAN}→{RESET} {WHITE}{}{RESET}", func.name);
                    }
                    
                    let total = start.elapsed();
                    print_result_ok(&format!("Compilation successful ({:.1}ms total)", 
                        total.as_secs_f64() * 1000.0));
                }
                Err(e) => {
                    print_fatal(&format!("IR conversion error: {}", e));
                    std::process::exit(1);
                }
            }
        }
        Err(e) => {
            print_fatal(&format!("Parse error: {}", e));
            std::process::exit(1);
        }
    }
}

fn compile_c(filename: &str) {
    let start = Instant::now();
    
    print_section(&format!("Compiling C: {CYAN}{filename}{RESET}"));
    
    let source = std::fs::read_to_string(filename).unwrap_or_else(|e| {
        print_fatal(&format!("Cannot read {}: {}", filename, e));
        std::process::exit(1);
    });
    
    // Full C pipeline: Preprocessor → Lexer → Parser → IR
    let t0 = Instant::now();
    match uadead_bib::frontend::c::compile_c_to_program(&source) {
        Ok(program) => {
            let t_compile = t0.elapsed();
            print_phase("⚡", "C Frontend", &format!("{} functions, {} structs ({:.1}ms)", 
                program.functions.len(), program.structs.len(),
                t_compile.as_secs_f64() * 1000.0));
            
            for func in &program.functions {
                println!("    {CYAN}→{RESET} {WHITE}{}{RESET}", func.name);
            }
            
            let total = start.elapsed();
            print_result_ok(&format!("Compilation successful ({:.1}ms total)", 
                total.as_secs_f64() * 1000.0));
        }
        Err(e) => {
            print_fatal(&format!("C compilation error: {}", e));
            std::process::exit(1);
        }
    }
}

fn run_ub_tests(filename: &str) {
    print_section(&format!("UB Test: {CYAN}{filename}{RESET}"));
    
    let source = std::fs::read_to_string(filename).unwrap_or_else(|e| {
        print_fatal(&format!("Cannot read {}: {}", filename, e));
        std::process::exit(1);
    });
    
    let mut lexer = uadead_bib::frontend::ada::ada_lexer::AdaLexer::new(&source);
    let (tokens, lines) = lexer.tokenize();
    let mut parser = uadead_bib::frontend::ada::ada_parser::AdaParser::new(tokens, lines);
    
    match parser.parse_compilation_unit() {
        Ok(unit) => {
            let mut detector = uadead_bib::frontend::ada::ada_ub_detector::AdaUBDetector::new();
            let violations = detector.analyze(&unit);
            
            let errors = violations.iter()
                .filter(|v| v.severity >= uadead_bib::frontend::ada::ada_ub_detector::AdaViolationSeverity::Error)
                .count();
            let warnings = violations.iter()
                .filter(|v| v.severity == uadead_bib::frontend::ada::ada_ub_detector::AdaViolationSeverity::Warning)
                .count();
            
            for v in &violations {
                match v.severity {
                    uadead_bib::frontend::ada::ada_ub_detector::AdaViolationSeverity::Fatal => {
                        print_fatal(&format!("L{}: {}", v.line, v.message));
                    }
                    uadead_bib::frontend::ada::ada_ub_detector::AdaViolationSeverity::Error => {
                        print_error(&format!("L{}: {}", v.line, v.message));
                    }
                    uadead_bib::frontend::ada::ada_ub_detector::AdaViolationSeverity::Warning => {
                        print_warn(&format!("L{}: {}", v.line, v.message));
                    }
                    uadead_bib::frontend::ada::ada_ub_detector::AdaViolationSeverity::Info => {
                        print_ok(&format!("L{}: {}", v.line, v.message));
                    }
                }
                if let Some(ref suggestion) = v.suggestion {
                    println!("    {DIM}💡 {suggestion}{RESET}");
                }
            }
            
            println!();
            if detector.has_errors() {
                println!("  {BG_RED}{WHITE}{BOLD} BLOCKED {RESET} {RED}{errors} errors, {warnings} warnings — compilation would be REFUSED{RESET}");
            } else if warnings > 0 {
                println!("  {YELLOW}{BOLD}⚠ PASS with {warnings} warnings{RESET}");
            } else {
                println!("  {BG_GREEN}{WHITE}{BOLD} CLEAN {RESET} {GREEN}No violations detected{RESET}");
            }
        }
        Err(e) => {
            print_error(&format!("Parse error (expected for UB test): {}", e));
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        print_banner();
        println!("  {BOLD}Usage:{RESET}");
        println!("    {CYAN}uadb{RESET} {WHITE}<file.ada>{RESET}              {DIM}Compile Ada source{RESET}");
        println!("    {CYAN}uadb{RESET} {WHITE}<file.c>{RESET}                {DIM}Compile C source{RESET}");
        println!("    {CYAN}uadb{RESET} {WHITE}ada{RESET} {DIM}<file.ada>{RESET}          {DIM}Compile Ada (explicit){RESET}");
        println!("    {CYAN}uadb{RESET} {WHITE}cc{RESET}  {DIM}<file.c>{RESET}            {DIM}Compile C (explicit){RESET}");
        println!("    {CYAN}uadb{RESET} {WHITE}--ub-test{RESET} {DIM}<file.ada>{RESET}    {DIM}Run UB Detector only{RESET}");
        println!("    {CYAN}uadb{RESET} {WHITE}--test-lexer{RESET} {DIM}<file>{RESET}     {DIM}Test Ada lexer{RESET}");
        println!();
        println!("  {BOLD}Philosophy:{RESET}");
        println!("    {RED}💀{RESET} UB = Compilation {RED}{BOLD}REFUSED{RESET}. No exceptions.");
        println!("    {RED}💀{RESET} Zero tolerance. If it {BOLD}CAN{RESET} be UB, it {RED}WON'T{RESET} compile.");
        println!("    {RED}💀{RESET} 35 static checks. Stricter than any Ada compiler.");
        println!();
        std::process::exit(0);
    }

    // Show compact banner for compilation
    println!();
    println!("  {CYAN}{BOLD}UADead-BIB v4.0{RESET} {DIM}— 💀 UB Zero Tolerance{RESET}");
    
    let command = &args[1];

    // Auto-detect by file extension
    if command.ends_with(".ada") || command.ends_with(".adb") || command.ends_with(".ads") {
        compile_ada(command);
        println!();
        return;
    }
    if command.ends_with(".c") || command.ends_with(".h") {
        compile_c(command);
        println!();
        return;
    }

    match command.as_str() {
        "ada" => {
            if args.len() < 3 {
                print_fatal("Missing Ada source file");
                println!("  {DIM}Usage: uadb ada <file.ada>{RESET}");
                std::process::exit(1);
            }
            compile_ada(&args[2]);
        }

        "cc" => {
            if args.len() < 3 {
                print_fatal("Missing C source file");
                println!("  {DIM}Usage: uadb cc <file.c>{RESET}");
                std::process::exit(1);
            }
            compile_c(&args[2]);
        }

        "--ub-test" => {
            if args.len() < 3 {
                print_fatal("Missing test file");
                println!("  {DIM}Usage: uadb --ub-test <file.ada>{RESET}");
                std::process::exit(1);
            }
            print_banner();
            run_ub_tests(&args[2]);
        }

        "--test-lexer" => {
            if args.len() < 3 {
                print_fatal("Missing source file");
                std::process::exit(1);
            }
            let source = std::fs::read_to_string(&args[2]).unwrap();
            let mut lexer = uadead_bib::frontend::ada::ada_lexer::AdaLexer::new(&source);
            loop {
                let t = lexer.next_token();
                println!("  {DIM}L{:3}{RESET} {WHITE}{:?}{RESET}", lexer.line, t);
                if t == uadead_bib::frontend::ada::ada_lexer::AdaToken::Eof {
                    break;
                }
            }
        }

        "--version" | "-v" => {
            print_banner();
        }

        other => {
            print_fatal(&format!("Unknown command: {}", other));
            println!("  {DIM}Use: uadb ada | uadb cc | uadb --ub-test{RESET}");
            std::process::exit(1);
        }
    }
    println!();
}
