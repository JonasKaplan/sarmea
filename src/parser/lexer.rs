use std::io::Read;

use crate::language_structures::tokens::SarmeaToken;

use super::stream_reader::StreamReader;

#[derive(Debug)]
pub enum SarmeaLexingError {
    InvalidString,
    InvalidNumber,
}

fn lex_string_literal<R: Read>(reader: &mut StreamReader<R>) -> Result<String, SarmeaLexingError> {
    let mut result = String::new();
    _ = reader.consume_count(1);
    let mut prev_char: char = '"';
    let mut curr_char: char = reader.peek().ok_or(SarmeaLexingError::InvalidString)?;
    _ = reader.consume_count(1);
    while !((curr_char == '"') && (prev_char != '\\')) {
        result.push(curr_char);
        prev_char = curr_char;
        curr_char = reader.peek().ok_or(SarmeaLexingError::InvalidString)?;
        _ = reader.consume_count(1);
    }
    return Ok(result);
}

pub fn lex<R: Read>(source: R) -> Result<Vec<SarmeaToken>, SarmeaLexingError> {
    let mut reader = StreamReader::new(source);
    let mut tokens: Vec<SarmeaToken> = Vec::new();
    let mut current_item: String = String::new();
    loop {
        let mut finish_identifier = true;
        let mut new_token: Option<SarmeaToken> = None;
        match reader.peek() {
            Some('(') => {
                new_token = Some(SarmeaToken::LeftParen);
                _ = reader.consume_count(1);
            },
            Some(')') => {
                new_token = Some(SarmeaToken::RightParen);
                _ = reader.consume_count(1);
            }
            Some('"') => {
                new_token = Some(SarmeaToken::StringLiteral(lex_string_literal(&mut reader)?));
            }
            Some(c) if c.is_whitespace() => {
                _ = reader.consume_count(1);
            },
            Some(c) => {
                finish_identifier = false;
                current_item.push(c);
                _ = reader.consume_count(1);
            }
            None => break,
        }
        if (finish_identifier || reader.peek().is_none()) && !current_item.is_empty() {
            if current_item.chars().all(|c| (c.is_ascii_digit() || (c == '-') || (c == '.'))) &&
               current_item.chars().any(|c| c.is_ascii_digit()) {
                tokens.push(SarmeaToken::NumericLiteral(current_item));
            } else {
                tokens.push(SarmeaToken::Identifier(current_item));
            }
            current_item = String::new();
        }
        if let Some(token) = new_token {
            tokens.push(token);
        }
    }
    return Ok(tokens);
}
