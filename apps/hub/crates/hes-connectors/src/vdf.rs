//! Tiny reader for Valve's KeyValues text format, which is what `libraryfolders.vdf` and
//! `appmanifest_*.acf` are written in. Only reads; never writes.

#[derive(Debug, Clone, PartialEq)]
pub enum Vdf {
    Str(String),
    Obj(Vec<(String, Vdf)>),
}

impl Vdf {
    pub fn get(&self, key: &str) -> Option<&Vdf> {
        match self {
            Vdf::Obj(entries) => entries
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case(key))
                .map(|(_, v)| v),
            Vdf::Str(_) => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Vdf::Str(value) => Some(value),
            Vdf::Obj(_) => None,
        }
    }

    pub fn entries(&self) -> &[(String, Vdf)] {
        match self {
            Vdf::Obj(entries) => entries,
            Vdf::Str(_) => &[],
        }
    }
}

pub fn parse(text: &str) -> Option<Vdf> {
    let tokens = tokenize(text);
    let mut pos = 0;
    let value = parse_object(&tokens, &mut pos, false)?;
    Some(value)
}

fn parse_object(tokens: &[Token], pos: &mut usize, expect_brace: bool) -> Option<Vdf> {
    if expect_brace {
        match tokens.get(*pos) {
            Some(Token::OpenBrace) => *pos += 1,
            _ => return None,
        }
    }
    let mut entries = Vec::new();
    loop {
        match tokens.get(*pos) {
            None => {
                return if expect_brace {
                    None
                } else {
                    Some(Vdf::Obj(entries))
                }
            }
            Some(Token::CloseBrace) => {
                *pos += 1;
                return Some(Vdf::Obj(entries));
            }
            Some(Token::OpenBrace) => return None,
            Some(Token::Str(key)) => {
                let key = key.clone();
                *pos += 1;
                let value = match tokens.get(*pos) {
                    Some(Token::Str(value)) => {
                        *pos += 1;
                        Vdf::Str(value.clone())
                    }
                    Some(Token::OpenBrace) => parse_object(tokens, pos, true)?,
                    _ => return None,
                };
                entries.push((key, value));
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Str(String),
    OpenBrace,
    CloseBrace,
}

fn tokenize(text: &str) -> Vec<Token> {
    let bytes = text.as_bytes();
    let mut tokens = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let byte = bytes[i];
        match byte {
            b' ' | b'\t' | b'\r' | b'\n' => i += 1,
            b'/' if i + 1 < bytes.len() && bytes[i + 1] == b'/' => {
                while i < bytes.len() && bytes[i] != b'\n' {
                    i += 1;
                }
            }
            b'{' => {
                tokens.push(Token::OpenBrace);
                i += 1;
            }
            b'}' => {
                tokens.push(Token::CloseBrace);
                i += 1;
            }
            b'"' => {
                i += 1;
                let mut value = String::new();
                while i < bytes.len() && bytes[i] != b'"' {
                    if bytes[i] == b'\\' && i + 1 < bytes.len() {
                        i += 1;
                        match bytes[i] {
                            b'n' => value.push('\n'),
                            b't' => value.push('\t'),
                            b'\\' => value.push('\\'),
                            b'"' => value.push('"'),
                            other => value.push(other as char),
                        }
                    } else {
                        // VDF files are UTF-8; push the whole scalar value.
                        let rest = &text[i..];
                        let ch = rest.chars().next().unwrap();
                        value.push(ch);
                        i += ch.len_utf8() - 1;
                    }
                    i += 1;
                }
                i += 1; // closing quote
                tokens.push(Token::Str(value));
            }
            _ => {
                // Unquoted token: read until whitespace or a brace.
                let start = i;
                while i < bytes.len()
                    && !matches!(bytes[i], b' ' | b'\t' | b'\r' | b'\n' | b'{' | b'}')
                {
                    i += 1;
                }
                if i > start {
                    tokens.push(Token::Str(text[start..i].to_owned()));
                } else {
                    i += 1;
                }
            }
        }
    }
    tokens
}
