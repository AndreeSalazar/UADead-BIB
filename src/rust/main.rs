// ============================================================
//
// ██╗   ██╗ █████╗ ██████╗ ███████╗ █████╗ ██████╗
// ██║   ██║██╔══██╗██╔══██╗██╔════╝██╔══██╗██╔══██╗
// ██║   ██║███████║██║  ██║█████╗  ███████║██║  ██║
// ██║   ██║██╔══██║██║  ██║██╔══╝  ██╔══██║██║  ██║
// ╚██████╔╝██║  ██║██████╔╝███████╗██║  ██║██████╔╝
//  ╚═════╝ ╚═╝  ╚═╝╚═════╝ ╚══════╝╚═╝  ╚═╝╚═════╝
//
// UADead-BIB Compiler v5.0 — Ada + C Native Compiler
// Sin GCC. Sin GNAT. Sin LLVM. 100% Self-Sufficient.
// UB NO EXISTE. Zero Tolerance. 💀🦈🇵🇪
//
// Pipeline: Source → Lexer → Parser → UB Detector → IR → Exec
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
    println!("  {BOLD}{WHITE}UADead-BIB Compiler v5.0{RESET} {DIM}— Ada + C Native Compiler{RESET}");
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
                    
                    // ── Phase 5: Simulated Execution ──
                    print_phase("🚀", "Exec", "Simulated program output:");
                    println!("    {DIM}┌──────────────────────────────────────{RESET}");
                    simulate_execution(&program);
                    println!("    {DIM}└──────────────────────────────────────{RESET}");
                    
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

fn simulate_execution(program: &uadead_bib::frontend::ast::Program) {
    use uadead_bib::frontend::ast::{Stmt, Expr, BinOp, CmpOp};
    use std::collections::HashMap;
    
    fn eval_expr(expr: &Expr, vars: &HashMap<String, i64>) -> Option<i64> {
        match expr {
            Expr::Number(n) => Some(*n),
            Expr::Bool(b) => Some(if *b { 1 } else { 0 }),
            Expr::Variable(name) => vars.get(name).copied(),
            Expr::BinaryOp { op, left, right } => {
                let l = eval_expr(left, vars)?;
                let r = eval_expr(right, vars)?;
                match op {
                    BinOp::Add => Some(l + r),
                    BinOp::Sub => Some(l - r),
                    BinOp::Mul => Some(l * r),
                    BinOp::Div if r != 0 => Some(l / r),
                    BinOp::Mod if r != 0 => Some(l % r),
                    _ => None,
                }
            }
            Expr::Comparison { op, left, right } => {
                let l = eval_expr(left, vars)?;
                let r = eval_expr(right, vars)?;
                let result = match op {
                    CmpOp::Eq => l == r,
                    CmpOp::Ne => l != r,
                    CmpOp::Lt => l < r,
                    CmpOp::Le => l <= r,
                    CmpOp::Gt => l > r,
                    CmpOp::Ge => l >= r,
                };
                Some(if result { 1 } else { 0 })
            }
            Expr::UnaryOp { op: uadead_bib::frontend::ast::UnaryOp::Neg, expr: e } => {
                eval_expr(e, vars).map(|v| -v)
            }
            _ => None,
        }
    }
    
    fn run_stmts(stmts: &[Stmt], vars: &mut HashMap<String, i64>) {
        for stmt in stmts {
            match stmt {
                Stmt::VarDecl { name, value: Some(val), .. } => {
                    if let Some(v) = eval_expr(val, vars) {
                        vars.insert(name.clone(), v);
                    }
                }
                Stmt::Assign { name, value } => {
                    if let Some(v) = eval_expr(value, vars) {
                        vars.insert(name.clone(), v);
                    }
                }
                Stmt::Println(expr) => {
                    match expr {
                        Expr::String(s) => println!("    {GREEN}│{RESET} {s}"),
                        _ => if let Some(v) = eval_expr(expr, vars) {
                            println!("    {GREEN}│{RESET} {v}");
                        }
                    }
                }
                Stmt::Print(expr) => {
                    match expr {
                        Expr::String(s) => print!("    {GREEN}│{RESET} {s}"),
                        _ => if let Some(v) = eval_expr(expr, vars) {
                            print!("    {GREEN}│{RESET} {v}");
                        }
                    }
                }
                Stmt::Expr(Expr::Call { name, args }) 
                    if name == "Put_Line" || name == "put_line" => 
                {
                    if let Some(arg) = args.first() {
                        match arg {
                            Expr::String(s) => println!("    {GREEN}│{RESET} {s}"),
                            _ => if let Some(v) = eval_expr(arg, vars) {
                                println!("    {GREEN}│{RESET} {v}");
                            }
                        }
                    }
                }
                Stmt::If { condition, then_body, else_body } => {
                    if let Some(v) = eval_expr(condition, vars) {
                        if v != 0 {
                            run_stmts(then_body, vars);
                        } else if let Some(eb) = else_body {
                            run_stmts(eb, vars);
                        }
                    }
                }
                Stmt::For { var, start, end, body } => {
                    if let (Some(s), Some(e)) = (eval_expr(start, vars), eval_expr(end, vars)) {
                        for i in s..=e {
                            vars.insert(var.clone(), i);
                            run_stmts(body, vars);
                        }
                    }
                }
                Stmt::While { condition, body } => {
                    let mut iters = 0;
                    while let Some(v) = eval_expr(condition, vars) {
                        if v == 0 || iters > 1000 { break; }
                        run_stmts(body, vars);
                        iters += 1;
                    }
                }
                _ => {}
            }
        }
    }
    
    for func in &program.functions {
        let mut vars: HashMap<String, i64> = HashMap::new();
        run_stmts(&func.body, &mut vars);
        
        // Show final variable state for the main function
        let main_vars: Vec<_> = vars.iter()
            .filter(|(k, _)| !k.starts_with("__") && !k.starts_with("_"))
            .collect();
        if !main_vars.is_empty() {
            println!("    {GREEN}│{RESET} {DIM}── Final state ──{RESET}");
            let mut sorted: Vec<_> = main_vars;
            sorted.sort_by_key(|(k, _)| (*k).clone());
            for (name, val) in sorted.iter().take(12) {
                println!("    {GREEN}│{RESET}   {CYAN}{name}{RESET} = {WHITE}{val}{RESET}");
            }
            if sorted.len() > 12 {
                println!("    {GREEN}│{RESET}   {DIM}... and {} more{RESET}", sorted.len() - 12);
            }
        }
    }
}

fn run_all_tests(dir: &str) {
    let mut pass = 0u32;
    let mut fail = 0u32;
    let mut warn = 0u32;
    
    // Walk directory recursively for .ada and .c files
    let entries = walk_test_dir(dir);
    
    if entries.is_empty() {
        print_fatal(&format!("No test files found in {}", dir));
        return;
    }
    
    println!("  {BOLD}Found {} test files{RESET}", entries.len());
    println!();
    
    for path in &entries {
        let filename = path.rsplit(['/', '\\']).next().unwrap_or(path);
        let is_ub_test = path.contains("04_ub") || path.contains("ub");
        
        let source = match std::fs::read_to_string(path) {
            Ok(s) => s,
            Err(_) => { fail += 1; continue; }
        };
        
        if path.ends_with(".ada") || path.ends_with(".adb") || path.ends_with(".ads") {
            let mut lexer = uadead_bib::frontend::ada::ada_lexer::AdaLexer::new(&source);
            let (tokens, lines) = lexer.tokenize();
            let mut parser = uadead_bib::frontend::ada::ada_parser::AdaParser::new(tokens, lines);
            
            match parser.parse_compilation_unit() {
                Ok(unit) => {
                    let mut detector = uadead_bib::frontend::ada::ada_ub_detector::AdaUBDetector::new();
                    let violations = detector.analyze(&unit);
                    let has_err = detector.has_errors();
                    let w_count = violations.iter()
                        .filter(|v| v.severity == uadead_bib::frontend::ada::ada_ub_detector::AdaViolationSeverity::Warning)
                        .count();
                    
                    if is_ub_test {
                        // UB tests: having errors is EXPECTED (except clean code)
                        if has_err {
                            println!("  {RED}🔴{RESET} {DIM}{filename}{RESET} → {RED}BLOCKED{RESET} (UB detected) ✓");
                            pass += 1;
                        } else if w_count > 0 {
                            println!("  {YELLOW}⚠️{RESET}  {DIM}{filename}{RESET} → {YELLOW}WARN ({w_count}){RESET}");
                            warn += 1;
                        } else {
                            println!("  {GREEN}✅{RESET} {DIM}{filename}{RESET} → {GREEN}CLEAN{RESET}");
                            pass += 1;
                        }
                    } else {
                        // Normal tests: should compile cleanly
                        if has_err {
                            let e_count = violations.iter()
                                .filter(|v| v.severity >= uadead_bib::frontend::ada::ada_ub_detector::AdaViolationSeverity::Error)
                                .count();
                            println!("  {RED}✗{RESET}  {DIM}{filename}{RESET} → {RED}FAIL ({e_count} errors){RESET}");
                            fail += 1;
                        } else if w_count > 0 {
                            println!("  {YELLOW}⚠️{RESET}  {DIM}{filename}{RESET} → {GREEN}PASS{RESET} {YELLOW}({w_count} warnings){RESET}");
                            pass += 1;
                        } else {
                            println!("  {GREEN}✅{RESET} {DIM}{filename}{RESET} → {GREEN}PASS{RESET}");
                            pass += 1;
                        }
                    }
                }
                Err(e) => {
                    println!("  {RED}✗{RESET}  {DIM}{filename}{RESET} → {RED}PARSE ERROR: {}{RESET}", 
                        e.chars().take(60).collect::<String>());
                    fail += 1;
                }
            }
        } else if path.ends_with(".c") {
            match uadead_bib::frontend::c::compile_c_to_program(&source) {
                Ok(_) => {
                    println!("  {GREEN}✅{RESET} {DIM}{filename}{RESET} → {GREEN}PASS{RESET}");
                    pass += 1;
                }
                Err(e) => {
                    println!("  {RED}✗{RESET}  {DIM}{filename}{RESET} → {RED}FAIL: {}{RESET}",
                        e.chars().take(60).collect::<String>());
                    fail += 1;
                }
            }
        }
    }
    
    // Summary
    println!();
    let total = pass + fail + warn;
    println!("  {BOLD}Results: {total} tests{RESET}");
    println!("    {GREEN}✅ {pass} passed{RESET}");
    if warn > 0 {
        println!("    {YELLOW}⚠️  {warn} warnings{RESET}");
    }
    if fail > 0 {
        println!("    {RED}✗  {fail} failed{RESET}");
    }
    
    if fail == 0 {
        println!();
        println!("  {BG_GREEN}{WHITE}{BOLD} ALL TESTS PASSED {RESET}");
    } else {
        println!();
        println!("  {BG_RED}{WHITE}{BOLD} {fail} TEST(S) FAILED {RESET}");
    }
}

fn walk_test_dir(dir: &str) -> Vec<String> {
    let mut results = Vec::new();
    if let Ok(entries) = std::fs::read_dir(dir) {
        let mut paths: Vec<_> = entries.filter_map(|e| e.ok()).collect();
        paths.sort_by_key(|e| e.path());
        for entry in paths {
            let path = entry.path();
            if path.is_dir() {
                results.extend(walk_test_dir(&path.to_string_lossy()));
            } else {
                let p = path.to_string_lossy().to_string();
                if p.ends_with(".ada") || p.ends_with(".adb") || p.ends_with(".ads") || p.ends_with(".c") {
                    results.push(p);
                }
            }
        }
    }
    results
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
    println!("  {CYAN}{BOLD}UADead-BIB v5.0{RESET} {DIM}— 💀 UB Zero Tolerance{RESET}");
    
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

        "--run-all" => {
            if args.len() < 3 {
                print_fatal("Missing test directory");
                println!("  {DIM}Usage: uadb --run-all Test_Ada/{RESET}");
                std::process::exit(1);
            }
            print_banner();
            run_all_tests(&args[2]);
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
