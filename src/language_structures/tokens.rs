// Things that only exist at parse time

#[derive(Debug, PartialEq)]
pub enum SarmeaToken {
    LeftParen,
    RightParen,
    Identifier(String),
    StringLiteral(String),
    NumericLiteral(String),
}
