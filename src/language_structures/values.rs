use std::rc::Rc;

// Things that only exist at runtime

#[derive(Debug, Clone)]
pub enum Value {
    Boolean(bool),
    Integer(i64),
    Floating(f64),
    String(String),
    Function(SarmeaFunction),
}

#[derive(Debug, Clone)]
pub enum SarmeaFunction {
    BuiltIn(BuiltInFunction),
    User(UserFunction),
}

pub type BuiltInFunction = fn(&[Value]) -> Result<Value, crate::interpreter1::SarmeaRuntimeError>;

#[derive(Debug, Clone)]
pub struct UserFunction {
    pub head: Rc<super::expressions::Expression>,
    pub scope: Vec<String>,
}
