// ============================================================
// Ada 83/95/2012 Lexer for UADead-BIB
// ============================================================
// Tokenizes Ada source code into AdaToken stream
// Pure Rust — no external dependencies
// Case-insensitive keyword matching (Ada standard)
// ============================================================

#[derive(Debug, Clone, PartialEq)]
pub enum AdaToken {
    // ── Ada Reserved Words (Ada 83/95/2012) ──────────────────
    // Ada is case-insensitive: BEGIN = Begin = begin
    Abort,
    Abs,
    Abstract,    // Ada 95
    Accept,
    Access,
    Aliased,     // Ada 95
    All,
    And,
    Array,
    At,
    Begin,
    Body,
    Case,
    Constant,
    Declare,
    Delay,
    Delta,
    Digits,
    Do,
    Else,
    Elsif,
    End,
    Entry,
    Exception,
    Exit,
    For,
    Function,
    Generic,
    Goto,
    If,
    In,
    Interface,   // Ada 2005
    Is,
    Limited,
    Loop,
    Mod,
    New,
    Not,
    Null,
    Of,
    Or,
    Others,
    Out,
    Overriding,  // Ada 2005
    Package,
    Pragma,
    Private,
    Procedure,
    Protected,   // Ada 95
    Raise,
    Range,
    Record,
    Rem,
    Renames,
    Requeue,     // Ada 95
    Return,
    Reverse,
    Select,
    Separate,
    Some,        // Ada 2012
    Subtype,
    Synchronized, // Ada 2005
    Tagged,      // Ada 95
    Task,
    Terminate,
    Then,
    Type,
    Until,       // Ada 95
    Use,
    When,
    While,
    With,
    Xor,

    // ── Ada 2012 Aspect names (used as contextual keywords) ──
    Pre,         // Pre => ...
    Post,        // Post => ...
    Contract,
    Invariant,

    // ── Identifiers and Literals ─────────────────────────────
    Identifier(String),
    IntLiteral(i64),
    FloatLiteral(f64),
    StringLiteral(String),
    CharLiteral(char),
    BasedLiteral(i64),    // 16#FF#, 2#1010#, 8#77#

    // ── Operators ────────────────────────────────────────────
    Plus,          // +
    Minus,         // -
    Star,          // *
    Slash,         // /
    Ampersand,     // &  (string concatenation in Ada)
    Assign,        // :=
    Eq,            // =
    NotEq,         // /=
    Less,          // <
    Greater,       // >
    LessEq,        // <=
    GreaterEq,     // >=
    DoubleDot,     // ..  (range)
    Arrow,         // =>  (association)
    Exponent,      // **  (exponentiation)
    BoxOp,         // <>  (box, default)
    Pipe,          // |   (alternative in case)

    // ── Delimiters ───────────────────────────────────────────
    LParen,        // (
    RParen,        // )
    Semicolon,     // ;
    Colon,         // :
    Comma,         // ,
    Dot,           // .
    Apostrophe,    // '  (attribute tick, e.g., Integer'Range)

    // ── EOF ──────────────────────────────────────────────────
    Eof,
}

pub struct AdaLexer {
    input: Vec<char>,
    position: usize,
    current_char: Option<char>,
    pub line: usize,
    pub column: usize,
    pub token_start_line: usize,
}

impl AdaLexer {
    pub fn new(input: &str) -> Self {
        let chars: Vec<char> = input.chars().collect();
        let current = chars.first().copied();
        Self {
            input: chars,
            position: 0,
            current_char: current,
            line: 1,
            column: 1,
            token_start_line: 1,
        }
    }

    fn advance(&mut self) {
        if let Some(ch) = self.current_char {
            if ch == '\n' {
                self.line += 1;
                self.column = 1;
            } else {
                self.column += 1;
            }
        }
        self.position += 1;
        self.current_char = self.input.get(self.position).copied();
    }

    fn peek(&self) -> Option<char> {
        self.input.get(self.position + 1).copied()
    }

    fn skip_whitespace(&mut self) {
        while let Some(ch) = self.current_char {
            if ch.is_ascii_whitespace() {
                self.advance();
            } else {
                break;
            }
        }
    }

    /// Ada uses -- for line comments
    fn skip_line_comment(&mut self) {
        while let Some(ch) = self.current_char {
            if ch == '\n' {
                self.advance();
                break;
            }
            self.advance();
        }
    }

    fn read_identifier(&mut self) -> String {
        let mut ident = String::new();
        while let Some(ch) = self.current_char {
            if ch.is_alphanumeric() || ch == '_' {
                ident.push(ch);
                self.advance();
            } else {
                break;
            }
        }
        ident
    }

    /// Read a number literal (integer, float, or based literal like 16#FF#)
    fn read_number(&mut self) -> AdaToken {
        let mut num_str = String::new();

        // Collect digits (possibly with underscores, which Ada allows in numeric literals)
        while let Some(ch) = self.current_char {
            if ch.is_ascii_digit() || ch == '_' {
                if ch != '_' {
                    num_str.push(ch);
                }
                self.advance();
            } else {
                break;
            }
        }

        // Check for based literal: base#digits#
        if self.current_char == Some('#') {
            let base: u32 = num_str.parse().unwrap_or(10);
            self.advance(); // skip first #
            let mut based_str = String::new();
            while let Some(ch) = self.current_char {
                if ch == '#' {
                    self.advance(); // skip closing #
                    break;
                }
                if ch != '_' {
                    based_str.push(ch);
                }
                self.advance();
            }
            let val = i64::from_str_radix(&based_str, base).unwrap_or(0);
            return AdaToken::BasedLiteral(val);
        }

        // Check for float: digits.digits
        if self.current_char == Some('.') {
            if let Some(next) = self.peek() {
                if next == '.' {
                    // This is ".." (DoubleDot), not a float decimal
                    let val: i64 = num_str.parse().unwrap_or(0);
                    return AdaToken::IntLiteral(val);
                }
                if next.is_ascii_digit() {
                    // Float literal
                    num_str.push('.');
                    self.advance(); // skip .
                    while let Some(ch) = self.current_char {
                        if ch.is_ascii_digit() || ch == '_' {
                            if ch != '_' {
                                num_str.push(ch);
                            }
                            self.advance();
                        } else {
                            break;
                        }
                    }
                    // Check for exponent: E or e
                    if let Some(ch) = self.current_char {
                        if ch == 'E' || ch == 'e' {
                            num_str.push('E');
                            self.advance();
                            if let Some(sign) = self.current_char {
                                if sign == '+' || sign == '-' {
                                    num_str.push(sign);
                                    self.advance();
                                }
                            }
                            while let Some(ch) = self.current_char {
                                if ch.is_ascii_digit() || ch == '_' {
                                    if ch != '_' {
                                        num_str.push(ch);
                                    }
                                    self.advance();
                                } else {
                                    break;
                                }
                            }
                        }
                    }
                    let val: f64 = num_str.parse().unwrap_or(0.0);
                    return AdaToken::FloatLiteral(val);
                }
            }
        }

        // Check for integer exponent: 2E5 means 2*10^5
        if let Some(ch) = self.current_char {
            if ch == 'E' || ch == 'e' {
                let base_val: f64 = num_str.parse().unwrap_or(0.0);
                self.advance();
                let mut exp_str = String::new();
                if let Some(sign) = self.current_char {
                    if sign == '+' || sign == '-' {
                        exp_str.push(sign);
                        self.advance();
                    }
                }
                while let Some(ch) = self.current_char {
                    if ch.is_ascii_digit() {
                        exp_str.push(ch);
                        self.advance();
                    } else {
                        break;
                    }
                }
                let exp: i32 = exp_str.parse().unwrap_or(0);
                let val = base_val * 10f64.powi(exp);
                return AdaToken::IntLiteral(val as i64);
            }
        }

        let val: i64 = num_str.parse().unwrap_or(0);
        AdaToken::IntLiteral(val)
    }

    /// Read a string literal: "hello world"
    fn read_string(&mut self) -> AdaToken {
        self.advance(); // skip opening "
        let mut s = String::new();
        loop {
            match self.current_char {
                None => break,
                Some('"') => {
                    self.advance();
                    // Ada doubles quotes inside strings: "He said ""hello"""
                    if self.current_char == Some('"') {
                        s.push('"');
                        self.advance();
                    } else {
                        break;
                    }
                }
                Some(ch) => {
                    s.push(ch);
                    self.advance();
                }
            }
        }
        AdaToken::StringLiteral(s)
    }

    /// Read a character literal: 'A'
    fn read_char_literal(&mut self) -> Option<AdaToken> {
        // In Ada, character literals are 'x' where x is a single character
        // But ' is also used as attribute tick (e.g., Integer'First)
        // Heuristic: if next char followed by another ', it's a char literal
        if let Some(ch) = self.peek() {
            let after = self.input.get(self.position + 2).copied();
            if after == Some('\'') {
                self.advance(); // skip opening '
                let c = ch;
                self.advance(); // skip the character
                self.advance(); // skip closing '
                return Some(AdaToken::CharLiteral(c));
            }
        }
        None
    }

    /// Match an identifier string to an Ada keyword token (case-insensitive)
    fn keyword_or_identifier(&self, ident: &str) -> AdaToken {
        match ident.to_lowercase().as_str() {
            "abort" => AdaToken::Abort,
            "abs" => AdaToken::Abs,
            "abstract" => AdaToken::Abstract,
            "accept" => AdaToken::Accept,
            "access" => AdaToken::Access,
            "aliased" => AdaToken::Aliased,
            "all" => AdaToken::All,
            "and" => AdaToken::And,
            "array" => AdaToken::Array,
            "at" => AdaToken::At,
            "begin" => AdaToken::Begin,
            "body" => AdaToken::Body,
            "case" => AdaToken::Case,
            "constant" => AdaToken::Constant,
            "declare" => AdaToken::Declare,
            "delay" => AdaToken::Delay,
            "delta" => AdaToken::Delta,
            "digits" => AdaToken::Digits,
            "do" => AdaToken::Do,
            "else" => AdaToken::Else,
            "elsif" => AdaToken::Elsif,
            "end" => AdaToken::End,
            "entry" => AdaToken::Entry,
            "exception" => AdaToken::Exception,
            "exit" => AdaToken::Exit,
            "for" => AdaToken::For,
            "function" => AdaToken::Function,
            "generic" => AdaToken::Generic,
            "goto" => AdaToken::Goto,
            "if" => AdaToken::If,
            "in" => AdaToken::In,
            "interface" => AdaToken::Interface,
            "is" => AdaToken::Is,
            "limited" => AdaToken::Limited,
            "loop" => AdaToken::Loop,
            "mod" => AdaToken::Mod,
            "new" => AdaToken::New,
            "not" => AdaToken::Not,
            "null" => AdaToken::Null,
            "of" => AdaToken::Of,
            "or" => AdaToken::Or,
            "others" => AdaToken::Others,
            "out" => AdaToken::Out,
            "overriding" => AdaToken::Overriding,
            "package" => AdaToken::Package,
            "pragma" => AdaToken::Pragma,
            "private" => AdaToken::Private,
            "procedure" => AdaToken::Procedure,
            "protected" => AdaToken::Protected,
            "raise" => AdaToken::Raise,
            "range" => AdaToken::Range,
            "record" => AdaToken::Record,
            "rem" => AdaToken::Rem,
            "renames" => AdaToken::Renames,
            "requeue" => AdaToken::Requeue,
            "return" => AdaToken::Return,
            "reverse" => AdaToken::Reverse,
            "select" => AdaToken::Select,
            "separate" => AdaToken::Separate,
            "some" => AdaToken::Some,
            "subtype" => AdaToken::Subtype,
            "synchronized" => AdaToken::Synchronized,
            "tagged" => AdaToken::Tagged,
            "task" => AdaToken::Task,
            "terminate" => AdaToken::Terminate,
            "then" => AdaToken::Then,
            "type" => AdaToken::Type,
            "until" => AdaToken::Until,
            "use" => AdaToken::Use,
            "when" => AdaToken::When,
            "while" => AdaToken::While,
            "with" => AdaToken::With,
            "xor" => AdaToken::Xor,
            // Ada 2012 aspect names (contextual)
            "pre" => AdaToken::Pre,
            "post" => AdaToken::Post,
            "contract" => AdaToken::Contract,
            "invariant" => AdaToken::Invariant,
            _ => AdaToken::Identifier(ident.to_string()),
        }
    }

    pub fn next_token(&mut self) -> AdaToken {
        self.skip_whitespace();
        self.token_start_line = self.line;

        match self.current_char {
            None => AdaToken::Eof,

            // -- line comment
            Some('-') if self.peek() == Some('-') => {
                self.skip_line_comment();
                self.next_token()
            }

            // String literal
            Some('"') => self.read_string(),

            // Character literal or attribute tick
            Some('\'') => {
                if let Some(tok) = self.read_char_literal() {
                    tok
                } else {
                    self.advance();
                    AdaToken::Apostrophe
                }
            }

            // Number
            Some(ch) if ch.is_ascii_digit() => self.read_number(),

            // Identifier or keyword
            Some(ch) if ch.is_ascii_alphabetic() || ch == '_' => {
                let ident = self.read_identifier();
                self.keyword_or_identifier(&ident)
            }

            // := (assignment) or : (colon)
            Some(':') => {
                self.advance();
                if self.current_char == Some('=') {
                    self.advance();
                    AdaToken::Assign
                } else {
                    AdaToken::Colon
                }
            }

            // => (arrow) or = (equality)
            Some('=') => {
                self.advance();
                if self.current_char == Some('>') {
                    self.advance();
                    AdaToken::Arrow
                } else {
                    AdaToken::Eq
                }
            }

            // /= (not equal) or / (divide)
            Some('/') => {
                self.advance();
                if self.current_char == Some('=') {
                    self.advance();
                    AdaToken::NotEq
                } else {
                    AdaToken::Slash
                }
            }

            // < <= <> (box)
            Some('<') => {
                self.advance();
                match self.current_char {
                    Some('=') => {
                        self.advance();
                        AdaToken::LessEq
                    }
                    Some('>') => {
                        self.advance();
                        AdaToken::BoxOp
                    }
                    _ => AdaToken::Less,
                }
            }

            // > >=
            Some('>') => {
                self.advance();
                if self.current_char == Some('=') {
                    self.advance();
                    AdaToken::GreaterEq
                } else {
                    AdaToken::Greater
                }
            }

            // * ** (exponent)
            Some('*') => {
                self.advance();
                if self.current_char == Some('*') {
                    self.advance();
                    AdaToken::Exponent
                } else {
                    AdaToken::Star
                }
            }

            // .. (range) or . (dot)
            Some('.') => {
                self.advance();
                if self.current_char == Some('.') {
                    self.advance();
                    AdaToken::DoubleDot
                } else {
                    AdaToken::Dot
                }
            }

            // - (minus, not comment since -- handled above)
            Some('-') => {
                self.advance();
                AdaToken::Minus
            }

            // Simple single-char tokens
            Some('+') => { self.advance(); AdaToken::Plus }
            Some('&') => { self.advance(); AdaToken::Ampersand }
            Some('|') => { self.advance(); AdaToken::Pipe }
            Some('(') => { self.advance(); AdaToken::LParen }
            Some(')') => { self.advance(); AdaToken::RParen }
            Some(';') => { self.advance(); AdaToken::Semicolon }
            Some(',') => { self.advance(); AdaToken::Comma }

            Some(ch) => {
                eprintln!(
                    "Ada Lexer: unexpected character '{}' at line {}:{}",
                    ch, self.line, self.column
                );
                self.advance();
                self.next_token()
            }
        }
    }

    pub fn tokenize(&mut self) -> (Vec<AdaToken>, Vec<usize>) {
        let mut tokens = Vec::new();
        let mut lines = Vec::new();
        loop {
            let tok = self.next_token();
            let line = self.token_start_line;
            let is_eof = tok == AdaToken::Eof;
            tokens.push(tok);
            lines.push(line);
            if is_eof {
                break;
            }
        }
        (tokens, lines)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hello_ada() {
        let source = r#"
            with Ada.Text_IO;
            procedure Hello is
            begin
                Ada.Text_IO.Put_Line("Hello, World!");
            end Hello;
        "#;
        let mut lexer = AdaLexer::new(source);
        let (tokens, _) = lexer.tokenize();
        assert_eq!(tokens[0], AdaToken::With);
        assert_eq!(tokens[1], AdaToken::Identifier("Ada".to_string()));
        assert_eq!(tokens[2], AdaToken::Dot);
        assert_eq!(tokens[3], AdaToken::Identifier("Text_IO".to_string()));
        assert_eq!(tokens[4], AdaToken::Semicolon);
        assert_eq!(tokens[5], AdaToken::Procedure);
        assert_eq!(tokens[6], AdaToken::Identifier("Hello".to_string()));
        assert_eq!(tokens[7], AdaToken::Is);
        assert_eq!(tokens[8], AdaToken::Begin);
    }

    #[test]
    fn test_case_insensitive() {
        let mut lexer = AdaLexer::new("PROCEDURE Begin END");
        assert_eq!(lexer.next_token(), AdaToken::Procedure);
        assert_eq!(lexer.next_token(), AdaToken::Begin);
        assert_eq!(lexer.next_token(), AdaToken::End);
    }

    #[test]
    fn test_operators() {
        let mut lexer = AdaLexer::new(":= => /= <= >= ** .. <>");
        assert_eq!(lexer.next_token(), AdaToken::Assign);
        assert_eq!(lexer.next_token(), AdaToken::Arrow);
        assert_eq!(lexer.next_token(), AdaToken::NotEq);
        assert_eq!(lexer.next_token(), AdaToken::LessEq);
        assert_eq!(lexer.next_token(), AdaToken::GreaterEq);
        assert_eq!(lexer.next_token(), AdaToken::Exponent);
        assert_eq!(lexer.next_token(), AdaToken::DoubleDot);
        assert_eq!(lexer.next_token(), AdaToken::BoxOp);
    }

    #[test]
    fn test_based_literal() {
        let mut lexer = AdaLexer::new("16#FF#");
        assert_eq!(lexer.next_token(), AdaToken::BasedLiteral(255));
    }

    #[test]
    fn test_underscores_in_numbers() {
        let mut lexer = AdaLexer::new("1_000_000");
        assert_eq!(lexer.next_token(), AdaToken::IntLiteral(1000000));
    }

    #[test]
    fn test_float_literal() {
        let mut lexer = AdaLexer::new("3.14");
        match lexer.next_token() {
            AdaToken::FloatLiteral(v) => assert!((v - 3.14).abs() < 1e-10),
            other => panic!("Expected FloatLiteral, got {:?}", other),
        }
    }

    #[test]
    fn test_char_literal() {
        let mut lexer = AdaLexer::new("'A'");
        assert_eq!(lexer.next_token(), AdaToken::CharLiteral('A'));
    }

    #[test]
    fn test_string_with_doubled_quotes() {
        let mut lexer = AdaLexer::new(r#""He said ""hello""" "#);
        assert_eq!(
            lexer.next_token(),
            AdaToken::StringLiteral("He said \"hello\"".to_string())
        );
    }

    #[test]
    fn test_comment_skip() {
        let mut lexer = AdaLexer::new("x -- this is a comment\ny");
        assert_eq!(lexer.next_token(), AdaToken::Identifier("x".to_string()));
        assert_eq!(lexer.next_token(), AdaToken::Identifier("y".to_string()));
    }

    #[test]
    fn test_range_type() {
        let source = "type Day is range 1 .. 31;";
        let mut lexer = AdaLexer::new(source);
        assert_eq!(lexer.next_token(), AdaToken::Type);
        assert_eq!(lexer.next_token(), AdaToken::Identifier("Day".to_string()));
        assert_eq!(lexer.next_token(), AdaToken::Is);
        assert_eq!(lexer.next_token(), AdaToken::Range);
        assert_eq!(lexer.next_token(), AdaToken::IntLiteral(1));
        assert_eq!(lexer.next_token(), AdaToken::DoubleDot);
        assert_eq!(lexer.next_token(), AdaToken::IntLiteral(31));
        assert_eq!(lexer.next_token(), AdaToken::Semicolon);
    }

    #[test]
    fn test_pragma_import() {
        let source = r#"pragma Import(C, my_func, "my_func");"#;
        let mut lexer = AdaLexer::new(source);
        assert_eq!(lexer.next_token(), AdaToken::Pragma);
        assert_eq!(lexer.next_token(), AdaToken::Identifier("Import".to_string()));
        assert_eq!(lexer.next_token(), AdaToken::LParen);
        assert_eq!(lexer.next_token(), AdaToken::Identifier("C".to_string()));
        assert_eq!(lexer.next_token(), AdaToken::Comma);
    }

    #[test]
    fn test_attribute_tick() {
        let source = "Integer'First";
        let mut lexer = AdaLexer::new(source);
        assert_eq!(lexer.next_token(), AdaToken::Identifier("Integer".to_string()));
        assert_eq!(lexer.next_token(), AdaToken::Apostrophe);
        assert_eq!(lexer.next_token(), AdaToken::Identifier("First".to_string()));
    }

    #[test]
    fn test_procedure_with_params() {
        let source = "procedure Swap(X, Y : in out Integer) is";
        let mut lexer = AdaLexer::new(source);
        assert_eq!(lexer.next_token(), AdaToken::Procedure);
        assert_eq!(lexer.next_token(), AdaToken::Identifier("Swap".to_string()));
        assert_eq!(lexer.next_token(), AdaToken::LParen);
        assert_eq!(lexer.next_token(), AdaToken::Identifier("X".to_string()));
        assert_eq!(lexer.next_token(), AdaToken::Comma);
        assert_eq!(lexer.next_token(), AdaToken::Identifier("Y".to_string()));
        assert_eq!(lexer.next_token(), AdaToken::Colon);
        assert_eq!(lexer.next_token(), AdaToken::In);
        assert_eq!(lexer.next_token(), AdaToken::Out);
        assert_eq!(lexer.next_token(), AdaToken::Identifier("Integer".to_string()));
        assert_eq!(lexer.next_token(), AdaToken::RParen);
        assert_eq!(lexer.next_token(), AdaToken::Is);
    }
}
