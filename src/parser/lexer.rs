use std::io::{BufRead, BufReader, Read};

use crate::language_structures::tokens::SarmeaToken;

#[derive(Debug)]
pub enum SarmeaLexingError {
    InvalidString,
    InvalidNumber,
    InvalidAscii,
    UnexpectedEOF,
}

enum ReadResult {
    EOF,
    Ok(char),
    Err(SarmeaLexingError),
}

impl ReadResult {
    fn into_result(self) -> Result<char, SarmeaLexingError> {
        return match self {
            Self::EOF => Err(SarmeaLexingError::UnexpectedEOF),
            Self::Err(e) => Err(e),
            Self::Ok(c) => Ok(c),
        }
    }
}

fn read_char<R: Read>(reader: &mut BufReader<R>) -> ReadResult {
    let mut buf: [u8; 1] = [0];
    match reader.read_exact(&mut buf) {
        Ok(_) => match char::from_u32(buf[0] as u32) {
            Some(c) => return ReadResult::Ok(c),
            None => return ReadResult::Err(SarmeaLexingError::InvalidAscii)
        },
        Err(_) => return ReadResult::EOF,
    }
    
}

fn identify_token(token: &String) -> SarmeaToken {
    if  token.chars().all(|c| (c.is_ascii_digit() || (c == '-') || (c == '.'))) &&
        token.chars().any(|c| c.is_ascii_digit()) {
        return SarmeaToken::NumericLiteral(token.clone());
    } else {
        return SarmeaToken::Identifier(token.clone());
    }
}

fn lex_string_literal<R: Read>(reader: &mut BufReader<R>) -> Result<String, SarmeaLexingError> {
    let mut result = String::new();
    _ = reader.consume(1);
    let mut prev_char: char = '"';
    let mut curr_char: char = read_char(reader).into_result()?;
    _ = reader.consume(1);
    while !((curr_char == '"') && (prev_char != '\\')) {
        result.push(curr_char);
        prev_char = curr_char;
        curr_char = read_char(reader).into_result()?;
    }
    return Ok(result);
}

pub fn lex<R: Read>(source: R) -> Result<Vec<SarmeaToken>, SarmeaLexingError> {
    let mut reader = BufReader::new(source);
    let mut tokens: Vec<SarmeaToken> = Vec::new();
    let mut current_item: String = String::new();
    let mut current_char: ReadResult;
    loop {
        current_char = read_char(&mut reader);
        match current_char {
            ReadResult::Ok('(') => {
                if !current_item.is_empty() {
                    tokens.push(identify_token(&current_item));
                    current_item.clear();
                }
                tokens.push(SarmeaToken::LeftParen);
            },
            ReadResult::Ok(')') => {
                if !current_item.is_empty() {
                    tokens.push(identify_token(&current_item));
                    current_item.clear();
                }
                tokens.push(SarmeaToken::RightParen);
            },
            ReadResult::Ok('"') => tokens.push(SarmeaToken::StringLiteral(lex_string_literal(&mut reader)?)),
            ReadResult::Ok(c) if !c.is_whitespace() => current_item.push(c),
            ReadResult::Ok(_whitespace) => {
                if !current_item.is_empty() {
                    tokens.push(identify_token(&current_item));
                    current_item.clear();
                }
            },
            ReadResult::Err(e) => return Err(e),
            ReadResult::EOF => break,
        }
    }
    return Ok(tokens);
}
