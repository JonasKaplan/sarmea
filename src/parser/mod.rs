mod stream_reader;
mod lexer;

use std::{io::Read, rc::Rc};

use crate::{language_structures::{expressions::{Expression, NumericLiteral}, tokens::SarmeaToken}, parser::lexer::{SarmeaLexingError, lex}};

#[derive(Debug)]
pub enum SarmeaParseError {
    LexingError(SarmeaLexingError),
    MismatchedParentheses,
    NoTokensLeft,
    InvalidNumericLiteral,
}

fn string_to_numeric_literal(s: &str) -> Result<NumericLiteral, SarmeaParseError> {
    if let Ok(integer) = s.parse::<i64>() {
        return Ok(NumericLiteral::Integer(integer));
    } else if let Ok(floating) = s.parse::<f64>() {
        return Ok(NumericLiteral::Floating(floating));
    } else {
        return Err(SarmeaParseError::InvalidNumericLiteral);
    }
}

pub fn parse_expression(parent: &mut Vec<Rc<Expression>>, tokens: &[SarmeaToken]) -> Result<usize, SarmeaParseError> {
    if tokens.is_empty() {
        return Err(SarmeaParseError::NoTokensLeft);
    }
    match &tokens[0] {
        SarmeaToken::Identifier(s) => {
            parent.push(Rc::new(Expression::Identifier(s.to_string())));
            return Ok(1);
        },
        SarmeaToken::NumericLiteral(s) => {
            parent.push(Rc::new(Expression::NumericLiteral(string_to_numeric_literal(s)?)));
            return Ok(1);
        },
        SarmeaToken::StringLiteral(s) => {
            parent.push(Rc::new(Expression::StringLiteral(s.to_string())));
            return Ok(1);
        }
        SarmeaToken::LeftParen => {
            let mut count: usize = 1;
            let mut expressions: Vec<Rc<Expression>> = Vec::new();
            if tokens.len() <= count {
                return Err(SarmeaParseError::NoTokensLeft);
            }
            while tokens[count] != SarmeaToken::RightParen {
                count += parse_expression(&mut expressions, &tokens[count..])?;
                if tokens.len() <= count {
                    return Err(SarmeaParseError::NoTokensLeft);
                }
            }
            count += 1;
            parent.push(Rc::new(Expression::List(expressions)));
            return Ok(count);
        }
        SarmeaToken::RightParen => {
            return Err(SarmeaParseError::MismatchedParentheses);
        }
    }
}

pub fn parse<R: Read>(source: R) -> Result<Vec<Rc<Expression>>, SarmeaParseError> {
    let tokens: Vec<SarmeaToken> = lex(source).map_err(SarmeaParseError::LexingError)?;
    let mut parent: Vec<Rc<Expression>> = Vec::new();
    let mut consumed: usize = 0;
    while consumed != tokens.len() {
        consumed += parse_expression(&mut parent, &tokens[consumed..])?;
    }
    return Ok(parent);
}
