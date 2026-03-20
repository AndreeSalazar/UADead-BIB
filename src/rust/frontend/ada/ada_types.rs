// ============================================================
// Ada Type System for UADead-BIB
// ============================================================
// Ada type environment: maps Ada types to resolved IR types
// Range checking, contracts, C ABI compatibility
// ============================================================

use crate::frontend::types::Type;

/// Resolved Ada type information
#[derive(Debug, Clone)]
pub struct ResolvedAdaType {
    pub ir_type: Type,
    pub range: Option<(i64, i64)>,
    pub is_constrained: bool,
}

/// C ABI type mapping for pragma Import(C, ...)
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CAbiType {
    CInt,
    CChar,
    CShort,
    CLong,
    CLongLong,
    CFloat,
    CDouble,
    CVoid,
    CPointer,
    CSizeT,
}

impl CAbiType {
    pub fn to_ir_type(self) -> Type {
        match self {
            CAbiType::CInt => Type::I32,
            CAbiType::CChar => Type::I8,
            CAbiType::CShort => Type::I16,
            CAbiType::CLong => Type::I64,
            CAbiType::CLongLong => Type::I64,
            CAbiType::CFloat => Type::F32,
            CAbiType::CDouble => Type::F64,
            CAbiType::CVoid => Type::Void,
            CAbiType::CPointer => Type::Pointer(Box::new(Type::Void)),
            CAbiType::CSizeT => Type::U64,
        }
    }
}

/// Ada type environment: tracks type declarations and resolves them
#[derive(Debug, Clone)]
pub struct AdaTypeEnv {
    types: Vec<(String, ResolvedAdaType)>,
    subtypes: Vec<(String, String, Option<(i64, i64)>)>,
}

impl AdaTypeEnv {
    pub fn new() -> Self {
        let mut env = Self {
            types: Vec::new(),
            subtypes: Vec::new(),
        };
        env.register_predefined_types();
        env
    }

    fn register_predefined_types(&mut self) {
        self.register("Integer", Type::I32, Some((-2_147_483_648, 2_147_483_647)));
        self.register("Natural", Type::I32, Some((0, 2_147_483_647)));
        self.register("Positive", Type::I32, Some((1, 2_147_483_647)));
        self.register("Float", Type::F32, None);
        self.register("Long_Float", Type::F64, None);
        self.register("Boolean", Type::Bool, None);
        self.register("Character", Type::I8, Some((0, 127)));
        self.register("String", Type::Str, None);

        // Interfaces.C types for pragma Import
        self.register("Interfaces.C.int", Type::I32, None);
        self.register("Interfaces.C.char", Type::I8, None);
        self.register("Interfaces.C.short", Type::I16, None);
        self.register("Interfaces.C.long", Type::I64, None);
        self.register("Interfaces.C.double", Type::F64, None);
        self.register("Interfaces.C.unsigned", Type::U32, None);

        // System-level types
        self.register("System.Address", Type::Pointer(Box::new(Type::Void)), None);

        // Sized integer types
        self.register("Integer_8", Type::I8, Some((-128, 127)));
        self.register("Integer_16", Type::I16, Some((-32768, 32767)));
        self.register("Integer_32", Type::I32, Some((-2_147_483_648, 2_147_483_647)));
        self.register("Integer_64", Type::I64, None);
        self.register("Unsigned_8", Type::U8, Some((0, 255)));
        self.register("Unsigned_16", Type::U16, Some((0, 65535)));
        self.register("Unsigned_32", Type::U32, None);
        self.register("Unsigned_64", Type::U64, None);
    }

    pub fn register(&mut self, name: &str, ir_type: Type, range: Option<(i64, i64)>) {
        self.types.push((
            name.to_string(),
            ResolvedAdaType {
                ir_type,
                range,
                is_constrained: range.is_some(),
            },
        ));
    }

    pub fn register_subtype(
        &mut self,
        name: &str,
        base: &str,
        range: Option<(i64, i64)>,
    ) {
        self.subtypes.push((name.to_string(), base.to_string(), range));
        if let Some(base_resolved) = self.resolve(base) {
            let ir_type = base_resolved.ir_type.clone();
            let effective_range = range.or(base_resolved.range);
            self.register(name, ir_type, effective_range);
        }
    }

    pub fn resolve(&self, name: &str) -> Option<&ResolvedAdaType> {
        self.types.iter().rev().find(|(n, _)| n == name).map(|(_, t)| t)
    }

    pub fn resolve_to_ir(&self, name: &str) -> Type {
        if let Some(resolved) = self.resolve(name) {
            resolved.ir_type.clone()
        } else {
            Type::Named(name.to_string())
        }
    }
}
