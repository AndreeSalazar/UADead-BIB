// ============================================================
// Ada.Strings — UADead-BIB Implementation
// ============================================================
// String manipulation packages for Ada
// Sin GNAT. Sin runtime externo. Solo UADead-BIB.
// ============================================================

/// Ada.Strings package specification
pub const ADA_STRINGS: &str = r#"
-- Ada.Strings (UADead-BIB implementation)
-- String handling support
package Ada.Strings is
   pragma Pure;
   
   Space      : constant Character := ' ';
   Wide_Space : constant Wide_Character := ' ';
   
   type Alignment is (Left, Right, Center);
   type Truncation is (Left, Right, Error);
   type Membership is (Inside, Outside);
   type Direction is (Forward, Backward);
   type Trim_End is (Left, Right, Both);
   
   Length_Error : exception;
   Pattern_Error : exception;
   Index_Error : exception;
   Translation_Error : exception;
end Ada.Strings;
"#;

/// Ada.Strings.Fixed package specification
pub const ADA_STRINGS_FIXED: &str = r#"
-- Ada.Strings.Fixed (UADead-BIB implementation)
-- Fixed-length string handling
with Ada.Strings.Maps;
package Ada.Strings.Fixed is
   pragma Preelaborate;
   
   -- "Copy" procedure
   procedure Move (Source  : in String;
                   Target  : out String;
                   Drop    : in Truncation := Error;
                   Justify : in Alignment := Left;
                   Pad     : in Character := Space);
   
   -- Search subprograms
   function Index (Source  : in String;
                   Pattern : in String;
                   Going   : in Direction := Forward;
                   Mapping : in Maps.Character_Mapping := Maps.Identity)
      return Natural;
   
   function Index (Source : in String;
                   Set    : in Maps.Character_Set;
                   Test   : in Membership := Inside;
                   Going  : in Direction := Forward)
      return Natural;
   
   function Index_Non_Blank (Source : in String;
                             Going  : in Direction := Forward)
      return Natural;
   
   function Count (Source  : in String;
                   Pattern : in String;
                   Mapping : in Maps.Character_Mapping := Maps.Identity)
      return Natural;
   
   function Count (Source : in String;
                   Set    : in Maps.Character_Set)
      return Natural;
   
   procedure Find_Token (Source : in String;
                         Set    : in Maps.Character_Set;
                         From   : in Positive;
                         Test   : in Membership;
                         First  : out Positive;
                         Last   : out Natural);
   
   -- String translation subprograms
   function Translate (Source  : in String;
                       Mapping : in Maps.Character_Mapping)
      return String;
   
   procedure Translate (Source  : in out String;
                        Mapping : in Maps.Character_Mapping);
   
   -- String transformation subprograms
   function Replace_Slice (Source : in String;
                           Low    : in Positive;
                           High   : in Natural;
                           By     : in String)
      return String;
   
   procedure Replace_Slice (Source : in Out String;
                            Low    : in Positive;
                            High   : in Natural;
                            By     : in String;
                            Drop   : in Truncation := Error;
                            Justify : in Alignment := Left;
                            Pad    : in Character := Space);
   
   function Insert (Source   : in String;
                    Before   : in Positive;
                    New_Item : in String)
      return String;
   
   procedure Insert (Source   : in Out String;
                     Before   : in Positive;
                     New_Item : in String;
                     Drop     : in Truncation := Error);
   
   function Overwrite (Source   : in String;
                       Position : in Positive;
                       New_Item : in String)
      return String;
   
   procedure Overwrite (Source   : in Out String;
                        Position : in Positive;
                        New_Item : in String;
                        Drop     : in Truncation := Right);
   
   function Delete (Source  : in String;
                    From    : in Positive;
                    Through : in Natural)
      return String;
   
   procedure Delete (Source  : in Out String;
                     From    : in Positive;
                     Through : in Natural;
                     Justify : in Alignment := Left;
                     Pad     : in Character := Space);
   
   -- String selector subprograms
   function Trim (Source : in String;
                  Side   : in Trim_End)
      return String;
   
   procedure Trim (Source  : in Out String;
                   Side    : in Trim_End;
                   Justify : in Alignment := Left;
                   Pad     : in Character := Space);
   
   function Trim (Source : in String;
                  Left   : in Maps.Character_Set;
                  Right  : in Maps.Character_Set)
      return String;
   
   procedure Trim (Source  : in Out String;
                   Left    : in Maps.Character_Set;
                   Right   : in Maps.Character_Set;
                   Justify : in Alignment := Strings.Left;
                   Pad     : in Character := Space);
   
   function Head (Source : in String;
                  Count  : in Natural;
                  Pad    : in Character := Space)
      return String;
   
   procedure Head (Source  : in Out String;
                   Count   : in Natural;
                   Justify : in Alignment := Left;
                   Pad     : in Character := Space);
   
   function Tail (Source : in String;
                  Count  : in Natural;
                  Pad    : in Character := Space)
      return String;
   
   procedure Tail (Source  : in Out String;
                   Count   : in Natural;
                   Justify : in Alignment := Left;
                   Pad     : in Character := Space);
   
   -- String constructor functions
   function "*" (Left : in Natural; Right : in Character) return String;
   function "*" (Left : in Natural; Right : in String) return String;
   
end Ada.Strings.Fixed;
"#;

/// Ada.Strings.Unbounded package specification
pub const ADA_STRINGS_UNBOUNDED: &str = r#"
-- Ada.Strings.Unbounded (UADead-BIB implementation)
-- Unbounded-length string handling
with Ada.Strings.Maps;
package Ada.Strings.Unbounded is
   pragma Preelaborate;
   
   type Unbounded_String is private;
   pragma Preelaborable_Initialization (Unbounded_String);
   
   Null_Unbounded_String : constant Unbounded_String;
   
   function Length (Source : in Unbounded_String) return Natural;
   
   -- Conversion, Concatenation, and Selection functions
   function To_Unbounded_String (Source : in String)
      return Unbounded_String;
   
   function To_Unbounded_String (Length : in Natural)
      return Unbounded_String;
   
   function To_String (Source : in Unbounded_String) return String;
   
   procedure Set_Unbounded_String (Target : out Unbounded_String;
                                   Source : in String);
   
   procedure Append (Source   : in Out Unbounded_String;
                     New_Item : in Unbounded_String);
   
   procedure Append (Source   : in Out Unbounded_String;
                     New_Item : in String);
   
   procedure Append (Source   : in Out Unbounded_String;
                     New_Item : in Character);
   
   function "&" (Left, Right : in Unbounded_String)
      return Unbounded_String;
   
   function "&" (Left : in Unbounded_String; Right : in String)
      return Unbounded_String;
   
   function "&" (Left : in String; Right : in Unbounded_String)
      return Unbounded_String;
   
   function "&" (Left : in Unbounded_String; Right : in Character)
      return Unbounded_String;
   
   function "&" (Left : in Character; Right : in Unbounded_String)
      return Unbounded_String;
   
   function Element (Source : in Unbounded_String;
                     Index  : in Positive)
      return Character;
   
   procedure Replace_Element (Source : in Out Unbounded_String;
                              Index  : in Positive;
                              By     : in Character);
   
   function Slice (Source : in Unbounded_String;
                   Low    : in Positive;
                   High   : in Natural)
      return String;
   
   function Unbounded_Slice (Source : in Unbounded_String;
                             Low    : in Positive;
                             High   : in Natural)
      return Unbounded_String;
   
   procedure Unbounded_Slice (Source : in Unbounded_String;
                              Target : out Unbounded_String;
                              Low    : in Positive;
                              High   : in Natural);
   
   function "=" (Left, Right : in Unbounded_String) return Boolean;
   function "=" (Left : in Unbounded_String; Right : in String) return Boolean;
   function "=" (Left : in String; Right : in Unbounded_String) return Boolean;
   
   function "<" (Left, Right : in Unbounded_String) return Boolean;
   function "<" (Left : in Unbounded_String; Right : in String) return Boolean;
   function "<" (Left : in String; Right : in Unbounded_String) return Boolean;
   
   function "<=" (Left, Right : in Unbounded_String) return Boolean;
   function ">" (Left, Right : in Unbounded_String) return Boolean;
   function ">=" (Left, Right : in Unbounded_String) return Boolean;
   
   -- Search subprograms (same as Fixed)
   function Index (Source  : in Unbounded_String;
                   Pattern : in String;
                   Going   : in Direction := Forward;
                   Mapping : in Maps.Character_Mapping := Maps.Identity)
      return Natural;
   
   function Count (Source  : in Unbounded_String;
                   Pattern : in String;
                   Mapping : in Maps.Character_Mapping := Maps.Identity)
      return Natural;
   
   -- String transformation subprograms
   function Replace_Slice (Source : in Unbounded_String;
                           Low    : in Positive;
                           High   : in Natural;
                           By     : in String)
      return Unbounded_String;
   
   procedure Replace_Slice (Source : in Out Unbounded_String;
                            Low    : in Positive;
                            High   : in Natural;
                            By     : in String);
   
   function Insert (Source   : in Unbounded_String;
                    Before   : in Positive;
                    New_Item : in String)
      return Unbounded_String;
   
   procedure Insert (Source   : in Out Unbounded_String;
                     Before   : in Positive;
                     New_Item : in String);
   
   function Overwrite (Source   : in Unbounded_String;
                       Position : in Positive;
                       New_Item : in String)
      return Unbounded_String;
   
   procedure Overwrite (Source   : in Out Unbounded_String;
                        Position : in Positive;
                        New_Item : in String);
   
   function Delete (Source  : in Unbounded_String;
                    From    : in Positive;
                    Through : in Natural)
      return Unbounded_String;
   
   procedure Delete (Source  : in Out Unbounded_String;
                     From    : in Positive;
                     Through : in Natural);
   
   function Trim (Source : in Unbounded_String;
                  Side   : in Trim_End)
      return Unbounded_String;
   
   procedure Trim (Source : in Out Unbounded_String;
                   Side   : in Trim_End);
   
   function Head (Source : in Unbounded_String;
                  Count  : in Natural;
                  Pad    : in Character := Space)
      return Unbounded_String;
   
   procedure Head (Source : in Out Unbounded_String;
                   Count  : in Natural;
                   Pad    : in Character := Space);
   
   function Tail (Source : in Unbounded_String;
                  Count  : in Natural;
                  Pad    : in Character := Space)
      return Unbounded_String;
   
   procedure Tail (Source : in Out Unbounded_String;
                   Count  : in Natural;
                   Pad    : in Character := Space);
   
   function "*" (Left : in Natural; Right : in Character)
      return Unbounded_String;
   
   function "*" (Left : in Natural; Right : in String)
      return Unbounded_String;
   
   function "*" (Left : in Natural; Right : in Unbounded_String)
      return Unbounded_String;
   
private
   type Unbounded_String is record
      Data   : access String;
      Length : Natural := 0;
   end record;
   
   Null_Unbounded_String : constant Unbounded_String := (null, 0);
end Ada.Strings.Unbounded;
"#;

/// Ada.Strings.Maps package specification
pub const ADA_STRINGS_MAPS: &str = r#"
-- Ada.Strings.Maps (UADead-BIB implementation)
-- Character set and mapping support
package Ada.Strings.Maps is
   pragma Pure;
   
   type Character_Set is private;
   pragma Preelaborable_Initialization (Character_Set);
   
   Null_Set : constant Character_Set;
   
   type Character_Range is record
      Low  : Character;
      High : Character;
   end record;
   
   type Character_Ranges is array (Positive range <>) of Character_Range;
   
   function To_Set (Ranges : in Character_Ranges) return Character_Set;
   function To_Set (Span : in Character_Range) return Character_Set;
   function To_Ranges (Set : in Character_Set) return Character_Ranges;
   
   function "=" (Left, Right : in Character_Set) return Boolean;
   function "not" (Right : in Character_Set) return Character_Set;
   function "and" (Left, Right : in Character_Set) return Character_Set;
   function "or" (Left, Right : in Character_Set) return Character_Set;
   function "xor" (Left, Right : in Character_Set) return Character_Set;
   function "-" (Left, Right : in Character_Set) return Character_Set;
   
   function Is_In (Element : in Character;
                   Set     : in Character_Set)
      return Boolean;
   
   function Is_Subset (Elements : in Character_Set;
                       Set      : in Character_Set)
      return Boolean;
   
   function "<=" (Left, Right : in Character_Set) return Boolean
      renames Is_Subset;
   
   subtype Character_Sequence is String;
   
   function To_Set (Sequence : in Character_Sequence) return Character_Set;
   function To_Set (Singleton : in Character) return Character_Set;
   function To_Sequence (Set : in Character_Set) return Character_Sequence;
   
   -- Character_Mapping
   type Character_Mapping is private;
   pragma Preelaborable_Initialization (Character_Mapping);
   
   function Value (Map     : in Character_Mapping;
                   Element : in Character)
      return Character;
   
   Identity : constant Character_Mapping;
   
   function To_Mapping (From, To : in Character_Sequence)
      return Character_Mapping;
   
   function To_Domain (Map : in Character_Mapping)
      return Character_Sequence;
   
   function To_Range (Map : in Character_Mapping)
      return Character_Sequence;
   
private
   type Character_Set is array (Character) of Boolean;
   pragma Pack (Character_Set);
   
   Null_Set : constant Character_Set := (others => False);
   
   type Character_Mapping is array (Character) of Character;
   
   Identity : constant Character_Mapping := 
      (Character'Val(0) => Character'Val(0),
       others => <>);  -- Identity mapping
end Ada.Strings.Maps;
"#;
