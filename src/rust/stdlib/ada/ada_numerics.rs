// ============================================================
// Ada.Numerics — UADead-BIB Implementation
// ============================================================
// Mathematical functions for Ada
// Sin GNAT. Sin runtime externo. Solo UADead-BIB.
// ============================================================

/// Ada.Numerics package specification
pub const ADA_NUMERICS: &str = r#"
-- Ada.Numerics (UADead-BIB implementation)
-- Mathematical constants and types
package Ada.Numerics is
   pragma Pure;
   
   Argument_Error : exception;
   
   Pi : constant := 3.14159_26535_89793_23846_26433_83279_50288_41971;
   e  : constant := 2.71828_18284_59045_23536_02874_71352_66249_77572;
   
end Ada.Numerics;
"#;

/// Ada.Numerics.Elementary_Functions package specification
pub const ADA_NUMERICS_ELEMENTARY: &str = r#"
-- Ada.Numerics.Elementary_Functions (UADead-BIB implementation)
-- Elementary mathematical functions
with Ada.Numerics;
generic
   type Float_Type is digits <>;
package Ada.Numerics.Generic_Elementary_Functions is
   pragma Pure;
   
   function Sqrt (X : Float_Type'Base) return Float_Type'Base;
   function Log (X : Float_Type'Base) return Float_Type'Base;
   function Log (X, Base : Float_Type'Base) return Float_Type'Base;
   function Exp (X : Float_Type'Base) return Float_Type'Base;
   function "**" (Left, Right : Float_Type'Base) return Float_Type'Base;
   
   function Sin (X : Float_Type'Base) return Float_Type'Base;
   function Sin (X, Cycle : Float_Type'Base) return Float_Type'Base;
   function Cos (X : Float_Type'Base) return Float_Type'Base;
   function Cos (X, Cycle : Float_Type'Base) return Float_Type'Base;
   function Tan (X : Float_Type'Base) return Float_Type'Base;
   function Tan (X, Cycle : Float_Type'Base) return Float_Type'Base;
   function Cot (X : Float_Type'Base) return Float_Type'Base;
   function Cot (X, Cycle : Float_Type'Base) return Float_Type'Base;
   
   function Arcsin (X : Float_Type'Base) return Float_Type'Base;
   function Arcsin (X, Cycle : Float_Type'Base) return Float_Type'Base;
   function Arccos (X : Float_Type'Base) return Float_Type'Base;
   function Arccos (X, Cycle : Float_Type'Base) return Float_Type'Base;
   function Arctan (Y : Float_Type'Base;
                    X : Float_Type'Base := 1.0)
      return Float_Type'Base;
   function Arctan (Y : Float_Type'Base;
                    X : Float_Type'Base := 1.0;
                    Cycle : Float_Type'Base)
      return Float_Type'Base;
   function Arccot (X : Float_Type'Base;
                    Y : Float_Type'Base := 1.0)
      return Float_Type'Base;
   function Arccot (X : Float_Type'Base;
                    Y : Float_Type'Base := 1.0;
                    Cycle : Float_Type'Base)
      return Float_Type'Base;
   
   function Sinh (X : Float_Type'Base) return Float_Type'Base;
   function Cosh (X : Float_Type'Base) return Float_Type'Base;
   function Tanh (X : Float_Type'Base) return Float_Type'Base;
   function Coth (X : Float_Type'Base) return Float_Type'Base;
   
   function Arcsinh (X : Float_Type'Base) return Float_Type'Base;
   function Arccosh (X : Float_Type'Base) return Float_Type'Base;
   function Arctanh (X : Float_Type'Base) return Float_Type'Base;
   function Arccoth (X : Float_Type'Base) return Float_Type'Base;
   
end Ada.Numerics.Generic_Elementary_Functions;

-- Instantiation for Float
with Ada.Numerics.Generic_Elementary_Functions;
package Ada.Numerics.Elementary_Functions is
   new Ada.Numerics.Generic_Elementary_Functions (Float);

-- Instantiation for Long_Float
with Ada.Numerics.Generic_Elementary_Functions;
package Ada.Numerics.Long_Elementary_Functions is
   new Ada.Numerics.Generic_Elementary_Functions (Long_Float);
"#;

/// Ada.Numerics.Float_Random package specification
pub const ADA_NUMERICS_RANDOM: &str = r#"
-- Ada.Numerics.Float_Random (UADead-BIB implementation)
-- Random number generation for floating-point
package Ada.Numerics.Float_Random is
   
   type Generator is limited private;
   
   subtype Uniformly_Distributed is Float range 0.0 .. 1.0;
   
   function Random (Gen : Generator) return Uniformly_Distributed;
   
   procedure Reset (Gen : in Generator);
   procedure Reset (Gen : in Generator; Initiator : in Integer);
   
   type State is private;
   
   procedure Save (Gen : in Generator; To_State : out State);
   procedure Reset (Gen : in Generator; From_State : in State);
   
   Max_Image_Width : constant := 80;
   
   function Image (Of_State : State) return String;
   function Value (Coded_State : String) return State;
   
private
   type State is record
      X : Integer := 1;
      Y : Integer := 2;
      Z : Integer := 3;
   end record;
   
   type Generator is record
      Current_State : State;
   end record;
end Ada.Numerics.Float_Random;
"#;

/// Ada.Numerics.Discrete_Random package specification
pub const ADA_NUMERICS_DISCRETE_RANDOM: &str = r#"
-- Ada.Numerics.Discrete_Random (UADead-BIB implementation)
-- Random number generation for discrete types
generic
   type Result_Subtype is (<>);
package Ada.Numerics.Discrete_Random is
   
   type Generator is limited private;
   
   function Random (Gen : Generator) return Result_Subtype;
   
   procedure Reset (Gen : in Generator);
   procedure Reset (Gen : in Generator; Initiator : in Integer);
   
   type State is private;
   
   procedure Save (Gen : in Generator; To_State : out State);
   procedure Reset (Gen : in Generator; From_State : in State);
   
   Max_Image_Width : constant := 80;
   
   function Image (Of_State : State) return String;
   function Value (Coded_State : String) return State;
   
private
   type State is record
      X : Integer := 1;
      Y : Integer := 2;
      Z : Integer := 3;
   end record;
   
   type Generator is record
      Current_State : State;
   end record;
end Ada.Numerics.Discrete_Random;
"#;

/// Ada.Numerics.Complex_Types package specification
pub const ADA_NUMERICS_COMPLEX: &str = r#"
-- Ada.Numerics.Generic_Complex_Types (UADead-BIB implementation)
-- Complex number support
generic
   type Real is digits <>;
package Ada.Numerics.Generic_Complex_Types is
   pragma Pure;
   
   type Complex is record
      Re, Im : Real'Base;
   end record;
   
   type Imaginary is private;
   
   i : constant Imaginary;
   j : constant Imaginary;
   
   function Re (X : Complex) return Real'Base;
   function Im (X : Complex) return Real'Base;
   function Im (X : Imaginary) return Real'Base;
   
   procedure Set_Re (X : in out Complex; Re : in Real'Base);
   procedure Set_Im (X : in Out Complex; Im : in Real'Base);
   
   function Compose_From_Cartesian (Re, Im : Real'Base) return Complex;
   function Compose_From_Cartesian (Re : Real'Base) return Complex;
   function Compose_From_Cartesian (Im : Imaginary) return Complex;
   
   function Modulus (X : Complex) return Real'Base;
   function "abs" (Right : Complex) return Real'Base renames Modulus;
   function Argument (X : Complex) return Real'Base;
   function Argument (X : Complex; Cycle : Real'Base) return Real'Base;
   
   function Compose_From_Polar (Modulus, Argument : Real'Base)
      return Complex;
   function Compose_From_Polar (Modulus, Argument, Cycle : Real'Base)
      return Complex;
   
   function "+" (Right : Complex) return Complex;
   function "-" (Right : Complex) return Complex;
   function Conjugate (X : Complex) return Complex;
   
   function "+" (Left, Right : Complex) return Complex;
   function "-" (Left, Right : Complex) return Complex;
   function "*" (Left, Right : Complex) return Complex;
   function "/" (Left, Right : Complex) return Complex;
   
   function "**" (Left : Complex; Right : Integer) return Complex;
   
private
   type Imaginary is new Real'Base;
   i : constant Imaginary := 1.0;
   j : constant Imaginary := 1.0;
end Ada.Numerics.Generic_Complex_Types;
"#;
