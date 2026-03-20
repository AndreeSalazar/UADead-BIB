// ============================================================
// UADead-BIB Ada Standard Library v1.0
// ============================================================
// PROPIA — Sin GNAT — Sin runtime externo
//
// Implementa los paquetes estándar de Ada 83/95/2012:
//   - Ada.Text_IO       (I/O de texto)
//   - Ada.Integer_Text_IO
//   - Ada.Float_Text_IO
//   - Ada.Strings       (manipulación de strings)
//   - Ada.Numerics      (funciones matemáticas)
//   - Ada.Calendar      (fecha/hora)
//   - Ada.Exceptions    (manejo de excepciones)
//   - Interfaces.C      (interoperabilidad con C)
//
// Sin GNAT. Sin GCC. Solo UADead-BIB. 💀🦈
// ============================================================

pub mod ada_text_io;
pub mod ada_strings;
pub mod ada_numerics;
pub mod ada_calendar;
pub mod ada_exceptions;
pub mod interfaces_c;

pub use ada_text_io::ADA_TEXT_IO;
pub use ada_strings::ADA_STRINGS;
pub use ada_numerics::ADA_NUMERICS;
pub use ada_calendar::ADA_CALENDAR;
pub use ada_exceptions::ADA_EXCEPTIONS;
pub use interfaces_c::INTERFACES_C;

/// Get Ada standard package declarations by name
pub fn get_ada_package(name: &str) -> Option<&'static str> {
    match name.to_lowercase().as_str() {
        "ada.text_io" | "ada.text_io.ads" => Some(ADA_TEXT_IO),
        "ada.integer_text_io" => Some(ada_text_io::ADA_INTEGER_TEXT_IO),
        "ada.float_text_io" => Some(ada_text_io::ADA_FLOAT_TEXT_IO),
        "ada.strings" | "ada.strings.ads" => Some(ADA_STRINGS),
        "ada.strings.fixed" => Some(ada_strings::ADA_STRINGS_FIXED),
        "ada.strings.unbounded" => Some(ada_strings::ADA_STRINGS_UNBOUNDED),
        "ada.strings.maps" => Some(ada_strings::ADA_STRINGS_MAPS),
        "ada.numerics" | "ada.numerics.ads" => Some(ADA_NUMERICS),
        "ada.numerics.elementary_functions" => Some(ada_numerics::ADA_NUMERICS_ELEMENTARY),
        "ada.numerics.float_random" => Some(ada_numerics::ADA_NUMERICS_RANDOM),
        "ada.calendar" | "ada.calendar.ads" => Some(ADA_CALENDAR),
        "ada.exceptions" | "ada.exceptions.ads" => Some(ADA_EXCEPTIONS),
        "interfaces.c" | "interfaces.c.ads" => Some(INTERFACES_C),
        "interfaces.c.strings" => Some(interfaces_c::INTERFACES_C_STRINGS),
        "system" | "system.ads" => Some(SYSTEM_PACKAGE),
        _ => None,
    }
}

/// Check if a symbol is from Ada standard library
pub fn is_ada_stdlib_symbol(name: &str) -> bool {
    let ada_symbols = [
        // Ada.Text_IO
        "Put", "Put_Line", "Get", "Get_Line", "New_Line",
        "Open", "Close", "Create", "Delete", "Reset",
        "End_Of_File", "End_Of_Line", "Set_Input", "Set_Output",
        // Ada.Strings
        "Length", "Slice", "Index", "Count", "Replace_Slice",
        "Insert", "Overwrite", "Delete", "Trim", "Head", "Tail",
        "To_String", "To_Unbounded_String", "Append",
        // Ada.Numerics
        "Sin", "Cos", "Tan", "Arcsin", "Arccos", "Arctan",
        "Sinh", "Cosh", "Tanh", "Exp", "Log", "Sqrt", "Abs",
        // Ada.Calendar
        "Clock", "Year", "Month", "Day", "Seconds",
        // Ada.Exceptions
        "Raise_Exception", "Exception_Name", "Exception_Message",
    ];
    ada_symbols.contains(&name)
}

/// System package (low-level)
pub const SYSTEM_PACKAGE: &str = r#"
-- System package (UADead-BIB implementation)
package System is
   type Address is private;
   Null_Address : constant Address;
   
   Storage_Unit : constant := 8;
   Word_Size    : constant := 64;
   Memory_Size  : constant := 2 ** 64;
   
   type Bit_Order is (High_Order_First, Low_Order_First);
   Default_Bit_Order : constant Bit_Order := Low_Order_First;
   
   subtype Priority is Integer range 0 .. 31;
   Default_Priority : constant Priority := 15;
   
private
   type Address is mod Memory_Size;
   Null_Address : constant Address := 0;
end System;
"#;
