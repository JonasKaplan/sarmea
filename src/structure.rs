use std::rc::Rc;

#[derive(Debug, Clone)]
pub enum Expression {
    StringLiteral(String),
    NumericLiteral(NumericLiteral),
    Identifier(String),
    ExpressionList(Vec<Rc<Expression>>),
}

#[derive(Debug, Clone, PartialEq)]
pub enum NumericLiteral {
    Integer(i64),
    Float(f64),
}
