// ============================================================
// Ada-C Interoperability v2.0 — Compilación Mixta Real
// ============================================================
// UADead-BIB Ada + C Mixed Compilation
//
// Soporta:
//   pragma Import(C, Ada_Name, "c_name")   — Ada llama C
//   pragma Export(C, Ada_Name, "c_name")   — C llama Ada
//   pragma Convention(C, Type_Name)        — Tipos compatibles
//   pragma Inline(Func_Name)               — Inline hints
//   with Import, Convention => C           — Ada 2012 aspects
//
// Pipeline mixto:
//   1. Ada source + C source → parsers separados
//   2. Ambos → IR unificado
//   3. Resolver símbolos cruzados (Ada↔C)
//   4. Generar un solo binario PE/ELF
//
// C ABI = puente universal entre Ada y C
//
// Sin GNAT. Sin GCC. Sin LLVM. Solo UADead-BIB. 💀🦈🇵🇪
// ============================================================

use std::collections::HashMap;

/// Foreign language convention
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Convention {
    /// Ada default calling convention
    Ada,
    /// C calling convention (cdecl on x86-64)
    C,
    /// Intrinsic (compiler built-in)
    Intrinsic,
    /// Assembler (inline assembly)
    Assembler,
}

impl Convention {
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "ada" => Some(Convention::Ada),
            "c" => Some(Convention::C),
            "intrinsic" => Some(Convention::Intrinsic),
            "assembler" => Some(Convention::Assembler),
            _ => None,
        }
    }
}

/// Import declaration for foreign functions
#[derive(Debug, Clone)]
pub struct ImportDecl {
    /// Convention (C, Ada, etc.)
    pub convention: Convention,
    /// Ada name of the subprogram
    pub ada_name: String,
    /// External link name (C symbol name)
    pub link_name: String,
    /// Parameter types (for type checking)
    pub param_types: Vec<String>,
    /// Return type (None for procedures)
    pub return_type: Option<String>,
}

/// Export declaration for Ada subprograms
#[derive(Debug, Clone)]
pub struct ExportDecl {
    /// Convention (C, Ada, etc.)
    pub convention: Convention,
    /// Ada name of the subprogram
    pub ada_name: String,
    /// External link name (C symbol name)
    pub link_name: String,
}

/// Type convention for C-compatible layout
#[derive(Debug, Clone)]
pub struct TypeConvention {
    /// Ada type name
    pub type_name: String,
    /// Convention
    pub convention: Convention,
}

/// Ada-C Interop Manager
pub struct AdaInterop {
    /// Imported C functions
    imports: HashMap<String, ImportDecl>,
    /// Exported Ada functions
    exports: HashMap<String, ExportDecl>,
    /// Type conventions
    type_conventions: HashMap<String, Convention>,
}

impl AdaInterop {
    pub fn new() -> Self {
        let mut interop = Self {
            imports: HashMap::new(),
            exports: HashMap::new(),
            type_conventions: HashMap::new(),
        };
        
        // Register standard C library functions
        interop.register_c_stdlib();
        
        interop
    }

    /// Register standard C library functions for import
    fn register_c_stdlib(&mut self) {
        // stdio.h
        self.add_import(ImportDecl {
            convention: Convention::C,
            ada_name: "C_Printf".to_string(),
            link_name: "printf".to_string(),
            param_types: vec!["chars_ptr".to_string()],
            return_type: Some("int".to_string()),
        });
        
        self.add_import(ImportDecl {
            convention: Convention::C,
            ada_name: "C_Puts".to_string(),
            link_name: "puts".to_string(),
            param_types: vec!["chars_ptr".to_string()],
            return_type: Some("int".to_string()),
        });

        // stdlib.h
        self.add_import(ImportDecl {
            convention: Convention::C,
            ada_name: "C_Malloc".to_string(),
            link_name: "malloc".to_string(),
            param_types: vec!["size_t".to_string()],
            return_type: Some("void_ptr".to_string()),
        });

        self.add_import(ImportDecl {
            convention: Convention::C,
            ada_name: "C_Free".to_string(),
            link_name: "free".to_string(),
            param_types: vec!["void_ptr".to_string()],
            return_type: None,
        });

        self.add_import(ImportDecl {
            convention: Convention::C,
            ada_name: "C_Exit".to_string(),
            link_name: "exit".to_string(),
            param_types: vec!["int".to_string()],
            return_type: None,
        });

        // string.h
        self.add_import(ImportDecl {
            convention: Convention::C,
            ada_name: "C_Strlen".to_string(),
            link_name: "strlen".to_string(),
            param_types: vec!["chars_ptr".to_string()],
            return_type: Some("size_t".to_string()),
        });

        self.add_import(ImportDecl {
            convention: Convention::C,
            ada_name: "C_Strcpy".to_string(),
            link_name: "strcpy".to_string(),
            param_types: vec!["chars_ptr".to_string(), "chars_ptr".to_string()],
            return_type: Some("chars_ptr".to_string()),
        });

        self.add_import(ImportDecl {
            convention: Convention::C,
            ada_name: "C_Memcpy".to_string(),
            link_name: "memcpy".to_string(),
            param_types: vec!["void_ptr".to_string(), "void_ptr".to_string(), "size_t".to_string()],
            return_type: Some("void_ptr".to_string()),
        });

        // math.h
        self.add_import(ImportDecl {
            convention: Convention::C,
            ada_name: "C_Sin".to_string(),
            link_name: "sin".to_string(),
            param_types: vec!["double".to_string()],
            return_type: Some("double".to_string()),
        });

        self.add_import(ImportDecl {
            convention: Convention::C,
            ada_name: "C_Cos".to_string(),
            link_name: "cos".to_string(),
            param_types: vec!["double".to_string()],
            return_type: Some("double".to_string()),
        });

        self.add_import(ImportDecl {
            convention: Convention::C,
            ada_name: "C_Sqrt".to_string(),
            link_name: "sqrt".to_string(),
            param_types: vec!["double".to_string()],
            return_type: Some("double".to_string()),
        });
    }

    /// Add an import declaration
    pub fn add_import(&mut self, import: ImportDecl) {
        self.imports.insert(import.ada_name.clone(), import);
    }

    /// Add an export declaration
    pub fn add_export(&mut self, export: ExportDecl) {
        self.exports.insert(export.ada_name.clone(), export);
    }

    /// Set convention for a type
    pub fn set_type_convention(&mut self, type_name: &str, convention: Convention) {
        self.type_conventions.insert(type_name.to_string(), convention);
    }

    /// Check if a name is an imported C function
    pub fn is_imported(&self, ada_name: &str) -> bool {
        self.imports.contains_key(ada_name)
    }

    /// Get import declaration
    pub fn get_import(&self, ada_name: &str) -> Option<&ImportDecl> {
        self.imports.get(ada_name)
    }

    /// Check if a name is exported
    pub fn is_exported(&self, ada_name: &str) -> bool {
        self.exports.contains_key(ada_name)
    }

    /// Get export declaration
    pub fn get_export(&self, ada_name: &str) -> Option<&ExportDecl> {
        self.exports.get(ada_name)
    }

    /// Get C link name for an Ada name
    pub fn get_link_name(&self, ada_name: &str) -> Option<&str> {
        if let Some(import) = self.imports.get(ada_name) {
            return Some(&import.link_name);
        }
        if let Some(export) = self.exports.get(ada_name) {
            return Some(&export.link_name);
        }
        None
    }

    /// Get convention for a type
    pub fn get_type_convention(&self, type_name: &str) -> Convention {
        self.type_conventions.get(type_name).copied().unwrap_or(Convention::Ada)
    }

    /// Parse pragma Import
    /// pragma Import(C, Ada_Name, "link_name");
    pub fn parse_pragma_import(&mut self, args: &[String]) -> Result<(), String> {
        if args.len() < 2 {
            return Err("pragma Import requires at least 2 arguments".to_string());
        }

        let convention = Convention::from_str(&args[0])
            .ok_or_else(|| format!("Unknown convention: {}", args[0]))?;
        
        let ada_name = args[1].clone();
        let link_name = if args.len() > 2 {
            args[2].trim_matches('"').to_string()
        } else {
            ada_name.clone()
        };

        self.add_import(ImportDecl {
            convention,
            ada_name,
            link_name,
            param_types: Vec::new(),
            return_type: None,
        });

        Ok(())
    }

    /// Parse pragma Export
    /// pragma Export(C, Ada_Name, "link_name");
    pub fn parse_pragma_export(&mut self, args: &[String]) -> Result<(), String> {
        if args.len() < 2 {
            return Err("pragma Export requires at least 2 arguments".to_string());
        }

        let convention = Convention::from_str(&args[0])
            .ok_or_else(|| format!("Unknown convention: {}", args[0]))?;
        
        let ada_name = args[1].clone();
        let link_name = if args.len() > 2 {
            args[2].trim_matches('"').to_string()
        } else {
            ada_name.clone()
        };

        self.add_export(ExportDecl {
            convention,
            ada_name,
            link_name,
        });

        Ok(())
    }

    /// Parse pragma Convention
    /// pragma Convention(C, Type_Name);
    pub fn parse_pragma_convention(&mut self, args: &[String]) -> Result<(), String> {
        if args.len() < 2 {
            return Err("pragma Convention requires 2 arguments".to_string());
        }

        let convention = Convention::from_str(&args[0])
            .ok_or_else(|| format!("Unknown convention: {}", args[0]))?;
        
        let type_name = args[1].clone();
        self.set_type_convention(&type_name, convention);

        Ok(())
    }

    /// Get all imports
    pub fn get_all_imports(&self) -> Vec<&ImportDecl> {
        self.imports.values().collect()
    }

    /// Get all exports
    pub fn get_all_exports(&self) -> Vec<&ExportDecl> {
        self.exports.values().collect()
    }
}

impl Default for AdaInterop {
    fn default() -> Self {
        Self::new()
    }
}

/// C type mapping for Ada types
pub fn ada_type_to_c(ada_type: &str) -> &'static str {
    match ada_type.to_lowercase().as_str() {
        "integer" => "int",
        "natural" => "unsigned int",
        "positive" => "unsigned int",
        "float" => "float",
        "long_float" => "double",
        "boolean" => "_Bool",
        "character" => "char",
        "interfaces.c.int" => "int",
        "interfaces.c.unsigned" => "unsigned int",
        "interfaces.c.char" => "char",
        "interfaces.c.size_t" => "size_t",
        "interfaces.c.double" => "double",
        "interfaces.c.void_ptr" => "void*",
        "interfaces.c.chars_ptr" => "char*",
        _ => "void*", // Default to void pointer for unknown types
    }
}

/// C type size for Ada types (in bytes)
pub fn ada_type_size(ada_type: &str) -> usize {
    match ada_type.to_lowercase().as_str() {
        "integer" | "natural" | "positive" => 4,
        "float" => 4,
        "long_float" => 8,
        "boolean" | "character" => 1,
        "interfaces.c.int" | "interfaces.c.unsigned" => 4,
        "interfaces.c.char" => 1,
        "interfaces.c.size_t" => 8,
        "interfaces.c.double" => 8,
        "interfaces.c.void_ptr" | "interfaces.c.chars_ptr" => 8,
        _ => 8, // Default to pointer size
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_interop_creation() {
        let interop = AdaInterop::new();
        assert!(interop.is_imported("C_Printf"));
        assert!(interop.is_imported("C_Malloc"));
    }

    #[test]
    fn test_pragma_import() {
        let mut interop = AdaInterop::new();
        let result = interop.parse_pragma_import(&[
            "C".to_string(),
            "My_Func".to_string(),
            "\"my_c_func\"".to_string(),
        ]);
        assert!(result.is_ok());
        assert!(interop.is_imported("My_Func"));
        assert_eq!(interop.get_link_name("My_Func"), Some("my_c_func"));
    }

    #[test]
    fn test_pragma_export() {
        let mut interop = AdaInterop::new();
        let result = interop.parse_pragma_export(&[
            "C".to_string(),
            "Ada_Proc".to_string(),
            "\"ada_proc\"".to_string(),
        ]);
        assert!(result.is_ok());
        assert!(interop.is_exported("Ada_Proc"));
    }

    #[test]
    fn test_type_mapping() {
        assert_eq!(ada_type_to_c("Integer"), "int");
        assert_eq!(ada_type_to_c("Long_Float"), "double");
        assert_eq!(ada_type_to_c("Interfaces.C.chars_ptr"), "char*");
    }
}
