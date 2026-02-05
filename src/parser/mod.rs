mod stream_reader;
mod lexer;

use std::{io::Read, rc::Rc};

use lexer::SarmeaToken;

use crate::{parser::{lexer::{SarmeaLexingError, lex}}, structure::Expression};

#[derive(Debug)]
pub enum SarmeaParseError {
    LexingError(SarmeaLexingError),
    MismatchedParentheses,
    NoTokensLeft,
}

pub fn parse_expression(parent: &mut Vec<Rc<Expression>>, tokens: &[SarmeaToken]) -> Result<usize, SarmeaParseError> {
    if tokens.len() == 0 {
        return Err(SarmeaParseError::NoTokensLeft);
    }
    match &tokens[0] {
        SarmeaToken::Identifier(s) => {
            parent.push(Rc::new(Expression::Identifier(s.to_string())));
            return Ok(1);
        },
        SarmeaToken::NumericLiteral(n) => {
            parent.push(Rc::new(Expression::NumericLiteral(n.clone())));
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
            parent.push(Rc::new(Expression::ExpressionList(expressions)));
            return Ok(count);
        }
        SarmeaToken::RightParen => {
            return Err(SarmeaParseError::MismatchedParentheses);
        }
    }
}

pub fn parse<R: Read>(source: R) -> Result<Vec<Rc<Expression>>, SarmeaParseError> {
    let tokens: Vec<SarmeaToken> = lex(source).map_err(|e| SarmeaParseError::LexingError(e))?;
    let mut parent: Vec<Rc<Expression>> = Vec::new();
    let mut consumed: usize = 0;
    while consumed != tokens.len() {
        consumed += parse_expression(&mut parent, &tokens[consumed..])?;
    }
    return Ok(parent);
}
