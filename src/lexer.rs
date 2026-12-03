#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenKind {
    // Literals & Identifiers
    Ident(String),
    IntLit(u32),
    CharLit(u8),
    StrLit(Vec<u8>),

    // Width suffixes
    DotB,
    DotW,
    DotL,

    // Sigils & Delimiters
    Slash,      // /
    Backslash,  // \
    Semicolon,  // ;
    Question,   // ?
    At,         // @
    LeftArrow,  // <-
    Eq,         // =
    LParen,     // (
    RParen,     // )

    // Operators
    Plus,       // +
    Minus,      // -
    Star,       // *
    Amp,        // &
    Pipe,       // |
    Caret,      // ^
    Shl,        // <<
    Shr,        // >>
    EqEq,       // ==
    NotEq,      // !=
    Lt,         // <
    Gt,         // >
    LtEq,       // <=
    GtEq,       // >=
    AmpAmp,     // &&
    PipePipe,   // ||

    // Keywords
    Syscall,
    Trap,
    Halt,
    Brk,
    Call,

    Newline,
    Eof,
}

#[derive(Debug, Clone)]
pub struct Token {
    pub kind: TokenKind,
    pub line: usize,
}

pub struct Lexer<'a> {
    src: &'a [u8],
    pos: usize,
    line: usize,
}

impl<'a> Lexer<'a> {
    pub fn new(source: &'a str) -> Self {
        let clean = source.strip_prefix('\u{FEFF}').unwrap_or(source);
        Self {
            src: clean.as_bytes(),
            pos: 0,
            line: 1,
        }
    }

    fn peek(&self) -> Option<u8> {
        self.src.get(self.pos).copied()
    }

    fn peek_next(&self) -> Option<u8> {
        self.src.get(self.pos + 1).copied()
    }

    fn advance(&mut self) -> Option<u8> {
        let b = self.peek()?;
        self.pos += 1;
        if b == b'\n' {
            self.line += 1;
        }
        Some(b)
    }

    pub fn tokenize(&mut self) -> Result<Vec<Token>, String> {
        let mut tokens = Vec::new();

        while let Some(b) = self.peek() {
            let line = self.line;

            // Whitespace (advance() increments self.line on '\n')
            if b == b' ' || b == b'\t' || b == b'\r' || b == b'\n' {
                self.advance();
                continue;
            }

            // Line comment `-- ...`
            if b == b'-' && self.peek_next() == Some(b'-') {
                while let Some(c) = self.peek() {
                    if c == b'\n' {
                        break;
                    }
                    self.advance();
                }
                continue;
            }

            // Width suffixes `.b`, `.w`, `.l`
            if b == b'.' {
                self.advance();
                match self.advance() {
                    Some(b'b') => tokens.push(Token { kind: TokenKind::DotB, line }),
                    Some(b'w') => tokens.push(Token { kind: TokenKind::DotW, line }),
                    Some(b'l') => tokens.push(Token { kind: TokenKind::DotL, line }),
                    other => {
                        return Err(format!(
                            "Line {}: invalid width suffix '.{:?}' (expected .b, .w, or .l)",
                            line,
                            other.map(|c| c as char)
                        ));
                    }
                }
                continue;
            }

            // String literal `"..."`
            if b == b'"' {
                self.advance();
                let mut bytes = Vec::new();
                loop {
                    match self.advance() {
                        None => return Err(format!("Line {}: unterminated string literal", line)),
                        Some(b'"') => break,
                        Some(b'\\') => match self.advance() {
                            Some(b'n') => bytes.push(b'\n'),
                            Some(b'r') => bytes.push(b'\r'),
                            Some(b't') => bytes.push(b'\t'),
                            Some(b'0') => bytes.push(0),
                            Some(b'\\') => bytes.push(b'\\'),
                            Some(b'"') => bytes.push(b'"'),
                            Some(other) => {
                                return Err(format!("Line {}: unknown escape '\\{}'", line, other as char));
                            }
                            None => return Err(format!("Line {}: unterminated escape", line)),
                        },
                        Some(ch) => bytes.push(ch),
                    }
                }
                tokens.push(Token {
                    kind: TokenKind::StrLit(bytes),
                    line,
                });
                continue;
            }

            // Character literal `'a'`
            if b == b'\'' {
                self.advance();
                let ch = match self.advance() {
                    Some(b'\\') => match self.advance() {
                        Some(b'n') => b'\n',
                        Some(b'r') => b'\r',
                        Some(b't') => b'\t',
                        Some(b'0') => 0,
                        Some(b'\\') => b'\\',
                        Some(b'\'') => b'\'',
                        _ => return Err(format!("Line {}: invalid char escape", line)),
                    },
                    Some(c) => c,
                    None => return Err(format!("Line {}: unterminated char literal", line)),
                };
                if self.advance() != Some(b'\'') {
                    return Err(format!("Line {}: expected closing single quote", line));
                }
                tokens.push(Token {
                    kind: TokenKind::CharLit(ch),
                    line,
                });
                continue;
            }

            // Hex literal `$FF0000`
            if b == b'$' {
                self.advance();
                let start = self.pos;
                while let Some(c) = self.peek() {
                    if c.is_ascii_hexdigit() || c == b'_' {
                        self.advance();
                    } else {
                        break;
                    }
                }
                let raw = std::str::from_utf8(&self.src[start..self.pos])
                    .unwrap()
                    .replace('_', "");
                let val = u32::from_str_radix(&raw, 16)
                    .map_err(|_| format!("Line {}: invalid hex literal '${}'", line, raw))?;
                tokens.push(Token {
                    kind: TokenKind::IntLit(val),
                    line,
                });
                continue;
            }

            // Numeric literal (`0x...` or decimal)
            if b.is_ascii_digit() {
                if b == b'0' && matches!(self.peek_next(), Some(b'x' | b'X')) {
                    self.advance();
                    self.advance();
                    let start = self.pos;
                    while let Some(c) = self.peek() {
                        if c.is_ascii_hexdigit() || c == b'_' {
                            self.advance();
                        } else {
                            break;
                        }
                    }
                    let raw = std::str::from_utf8(&self.src[start..self.pos])
                        .unwrap()
                        .replace('_', "");
                    let val = u32::from_str_radix(&raw, 16)
                        .map_err(|_| format!("Line {}: invalid hex literal '0x{}'", line, raw))?;
                    tokens.push(Token {
                        kind: TokenKind::IntLit(val),
                        line,
                    });
                } else {
                    let start = self.pos;
                    while let Some(c) = self.peek() {
                        if c.is_ascii_digit() || c == b'_' {
                            self.advance();
                        } else {
                            break;
                        }
                    }
                    let raw = std::str::from_utf8(&self.src[start..self.pos])
                        .unwrap()
                        .replace('_', "");
                    let val = raw
                        .parse::<u32>()
                        .map_err(|_| format!("Line {}: invalid integer '{}'", line, raw))?;
                    tokens.push(Token {
                        kind: TokenKind::IntLit(val),
                        line,
                    });
                }
                continue;
            }

            // Identifiers & Keywords
            if b.is_ascii_alphabetic() || b == b'_' {
                let start = self.pos;
                while let Some(c) = self.peek() {
                    if c.is_ascii_alphanumeric() || c == b'_' {
                        self.advance();
                    } else {
                        break;
                    }
                }
                let word = std::str::from_utf8(&self.src[start..self.pos]).unwrap();
                let kind = match word {
                    "syscall" => TokenKind::Syscall,
                    "trap" => TokenKind::Trap,
                    "halt" => TokenKind::Halt,
                    "brk" => TokenKind::Brk,
                    "call" => TokenKind::Call,
                    _ => TokenKind::Ident(word.to_string()),
                };
                tokens.push(Token { kind, line });
                continue;
            }

            // Multi-char and single-char punctuation/operators
            self.advance();
            let kind = match b {
                b'/' => TokenKind::Slash,
                b'\\' => TokenKind::Backslash,
                b';' => TokenKind::Semicolon,
                b'?' => TokenKind::Question,
                b'@' => TokenKind::At,
                b'(' => TokenKind::LParen,
                b')' => TokenKind::RParen,
                b'+' => TokenKind::Plus,
                b'-' => TokenKind::Minus,
                b'*' => TokenKind::Star,
                b'^' => TokenKind::Caret,
                b'<' => match self.peek() {
                    Some(b'-') => {
                        self.advance();
                        TokenKind::LeftArrow
                    }
                    Some(b'<') => {
                        self.advance();
                        TokenKind::Shl
                    }
                    Some(b'=') => {
                        self.advance();
                        TokenKind::LtEq
                    }
                    _ => TokenKind::Lt,
                },
                b'>' => match self.peek() {
                    Some(b'>') => {
                        self.advance();
                        TokenKind::Shr
                    }
                    Some(b'=') => {
                        self.advance();
                        TokenKind::GtEq
                    }
                    _ => TokenKind::Gt,
                },
                b'=' => {
                    if self.peek() == Some(b'=') {
                        self.advance();
                        TokenKind::EqEq
                    } else {
                        TokenKind::Eq
                    }
                }
                b'!' => {
                    if self.peek() == Some(b'=') {
                        self.advance();
                        TokenKind::NotEq
                    } else {
                        return Err(format!("Line {}: unexpected '!' (use '!=')", line));
                    }
                }
                b'&' => {
                    if self.peek() == Some(b'&') {
                        self.advance();
                        TokenKind::AmpAmp
                    } else {
                        TokenKind::Amp
                    }
                }
                b'|' => {
                    if self.peek() == Some(b'|') {
                        self.advance();
                        TokenKind::PipePipe
                    } else {
                        TokenKind::Pipe
                    }
                }
                other => {
                    return Err(format!("Line {}: unexpected byte 0x{:02X}", line, other));
                }
            };

            tokens.push(Token { kind, line });
        }

        tokens.push(Token {
            kind: TokenKind::Eof,
            line: self.line,
        });
        Ok(tokens)
    }
}