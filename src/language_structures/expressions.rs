use std::rc::Rc;

// Final stage before runtime

#[derive(Debug, Clone)]
pub enum Expression {
    StringLiteral(String),
    NumericLiteral(NumericLiteral),
    Identifier(String),
    List(Vec<Rc<Expression>>),
}

#[derive(Debug, Clone, PartialEq)]
pub enum NumericLiteral {
    Integer(i64),
    Floating(f64),
}
