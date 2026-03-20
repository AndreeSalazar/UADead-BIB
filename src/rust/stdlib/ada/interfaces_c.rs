// ============================================================
// Interfaces.C — UADead-BIB Implementation
// ============================================================
// C interoperability for Ada (pragma Import/Export)
// Sin GNAT. Sin runtime externo. Solo UADead-BIB.
// ============================================================

/// Interfaces.C package specification
pub const INTERFACES_C: &str = r#"
-- Interfaces.C (UADead-BIB implementation)
-- C language interoperability
package Interfaces.C is
   pragma Pure;
   
   -- Character types
   type char is new Character;
   nul : constant char := char'Val(0);
   
   function To_C (Item : Character) return char;
   function To_Ada (Item : char) return Character;
   
   type char_array is array (size_t range <>) of aliased char;
   pragma Pack (char_array);
   
   function Is_Nul_Terminated (Item : char_array) return Boolean;
   function To_C (Item : String; Append_Nul : Boolean := True)
      return char_array;
   function To_Ada (Item : char_array; Trim_Nul : Boolean := True)
      return String;
   
   procedure To_C (Item : in String;
                   Target : out char_array;
                   Count : out size_t;
                   Append_Nul : in Boolean := True);
   
   procedure To_Ada (Item : in char_array;
                     Target : out String;
                     Count : out Natural;
                     Trim_Nul : in Boolean := True);
   
   -- Wide character types
   type wchar_t is new Wide_Character;
   wide_nul : constant wchar_t := wchar_t'Val(0);
   
   function To_C (Item : Wide_Character) return wchar_t;
   function To_Ada (Item : wchar_t) return Wide_Character;
   
   type wchar_array is array (size_t range <>) of aliased wchar_t;
   pragma Pack (wchar_array);
   
   function Is_Nul_Terminated (Item : wchar_array) return Boolean;
   function To_C (Item : Wide_String; Append_Nul : Boolean := True)
      return wchar_array;
   function To_Ada (Item : wchar_array; Trim_Nul : Boolean := True)
      return Wide_String;
   
   -- Signed integer types
   type signed_char is range -128 .. 127;
   for signed_char'Size use 8;
   
   type short is range -32768 .. 32767;
   for short'Size use 16;
   
   type int is range -2**31 .. 2**31 - 1;
   for int'Size use 32;
   
   type long is range -2**63 .. 2**63 - 1;
   for long'Size use 64;
   
   type long_long is range -2**63 .. 2**63 - 1;
   for long_long'Size use 64;
   
   -- Unsigned integer types
   type unsigned_char is mod 2**8;
   for unsigned_char'Size use 8;
   
   type unsigned_short is mod 2**16;
   for unsigned_short'Size use 16;
   
   type unsigned is mod 2**32;
   for unsigned'Size use 32;
   
   type unsigned_long is mod 2**64;
   for unsigned_long'Size use 64;
   
   type unsigned_long_long is mod 2**64;
   for unsigned_long_long'Size use 64;
   
   -- Floating-point types
   type C_float is new Float;
   type double is new Long_Float;
   type long_double is new Long_Long_Float;
   
   -- Size types
   type size_t is mod 2**64;
   for size_t'Size use 64;
   
   type ptrdiff_t is range -2**63 .. 2**63 - 1;
   for ptrdiff_t'Size use 64;
   
   -- Pointer types
   type void_ptr is private;
   Null_Ptr : constant void_ptr;
   
   -- Bit field support
   subtype Bit_Field is unsigned;
   
   -- Terminator error
   Terminator_Error : exception;
   
private
   type void_ptr is new System.Address;
   Null_Ptr : constant void_ptr := void_ptr(System.Null_Address);
end Interfaces.C;
"#;

/// Interfaces.C.Strings package specification
pub const INTERFACES_C_STRINGS: &str = r#"
-- Interfaces.C.Strings (UADead-BIB implementation)
-- C string handling
with Interfaces.C;
package Interfaces.C.Strings is
   pragma Preelaborate;
   
   type chars_ptr is private;
   pragma Preelaborable_Initialization (chars_ptr);
   
   type chars_ptr_array is array (size_t range <>) of aliased chars_ptr;
   
   Null_Ptr : constant chars_ptr;
   
   function To_Chars_Ptr (Item : access char_array;
                          Nul_Check : Boolean := False)
      return chars_ptr;
   
   function New_Char_Array (Chars : char_array) return chars_ptr;
   function New_String (Str : String) return chars_ptr;
   
   procedure Free (Item : in Out chars_ptr);
   
   Dereference_Error : exception;
   
   function Value (Item : chars_ptr) return char_array;
   function Value (Item : chars_ptr; Length : size_t) return char_array;
   function Value (Item : chars_ptr) return String;
   function Value (Item : chars_ptr; Length : size_t) return String;
   
   function Strlen (Item : chars_ptr) return size_t;
   
   procedure Update (Item : in chars_ptr;
                     Offset : in size_t;
                     Chars : in char_array;
                     Check : in Boolean := True);
   
   procedure Update (Item : in chars_ptr;
                     Offset : in size_t;
                     Str : in String;
                     Check : in Boolean := True);
   
   Update_Error : exception;
   
private
   type chars_ptr is access all char;
   Null_Ptr : constant chars_ptr := null;
end Interfaces.C.Strings;
"#;

/// Interfaces.C.Pointers package specification
pub const INTERFACES_C_POINTERS: &str = r#"
-- Interfaces.C.Pointers (UADead-BIB implementation)
-- Generic C pointer operations
with Interfaces.C;
generic
   type Index is (<>);
   type Element is private;
   type Element_Array is array (Index range <>) of aliased Element;
   Default_Terminator : Element;
package Interfaces.C.Pointers is
   pragma Preelaborate;
   
   type Pointer is access all Element;
   for Pointer'Size use Standard'Address_Size;
   
   function Value (Ref : Pointer) return Element_Array;
   function Value (Ref : Pointer; Length : ptrdiff_t) return Element_Array;
   function Value (Ref : Pointer; Terminator : Element) return Element_Array;
   
   Pointer_Error : exception;
   
   function "+" (Left : Pointer; Right : ptrdiff_t) return Pointer;
   function "+" (Left : ptrdiff_t; Right : Pointer) return Pointer;
   function "-" (Left : Pointer; Right : ptrdiff_t) return Pointer;
   function "-" (Left, Right : Pointer) return ptrdiff_t;
   
   procedure Increment (Ref : in Out Pointer);
   procedure Decrement (Ref : in Out Pointer);
   
   pragma Convention (Intrinsic, "+");
   pragma Convention (Intrinsic, "-");
   pragma Convention (Intrinsic, Increment);
   pragma Convention (Intrinsic, Decrement);
   
   function Virtual_Length (Ref : Pointer;
                            Terminator : Element := Default_Terminator)
      return ptrdiff_t;
   
   procedure Copy_Terminated_Array (Source : Pointer;
                                    Target : Pointer;
                                    Limit : ptrdiff_t := ptrdiff_t'Last;
                                    Terminator : Element := Default_Terminator);
   
   procedure Copy_Array (Source : Pointer;
                         Target : Pointer;
                         Length : ptrdiff_t);
   
end Interfaces.C.Pointers;
"#;
