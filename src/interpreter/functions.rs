use std::env::args;

use crate::interpreter::{SarmeaFunction, SarmeaRuntimeError, Value};

pub fn add(values: &[Value]) -> Result<Value, SarmeaRuntimeError> {
    if values.len() != 2 {
        return Err(SarmeaRuntimeError::WrongArgumentCount);
    }
    match &values[..2] {
        [Value::Integer(a), Value::Integer(b)] => Ok(Value::Integer(a + b)),
        [Value::Floating(a), Value::Floating(b)] => Ok(Value::Floating(a + b)),
        [..] => Err(SarmeaRuntimeError::WrongArgumentType),
    }
}

pub fn subtract(values: &[Value]) -> Result<Value, SarmeaRuntimeError> {
    if values.len() != 2 {
        return Err(SarmeaRuntimeError::WrongArgumentCount);
    }
    match (values.get(0).unwrap(), values.get(1).unwrap()) {
        (Value::Integer(a), Value::Integer(b)) => Ok(Value::Integer(a - b)),
        (Value::Floating(a), Value::Floating(b)) => Ok(Value::Floating(a - b)),
        (_, _) => return Err(SarmeaRuntimeError::WrongArgumentType),
    }
}

pub fn multiply(values: &[Value]) -> Result<Value, SarmeaRuntimeError> {
    if values.len() != 2 {
        return Err(SarmeaRuntimeError::WrongArgumentCount);
    }
    match (values.get(0).unwrap(), values.get(1).unwrap()) {
        (Value::Integer(a), Value::Integer(b)) => Ok(Value::Integer(a * b)),
        (Value::Floating(a), Value::Floating(b)) => Ok(Value::Floating(a * b)),
        (_, _) => return Err(SarmeaRuntimeError::WrongArgumentType),
    }
}

pub fn equal(values: &[Value]) -> Result<Value, SarmeaRuntimeError> {
    if values.len() != 2 {
        return Err(SarmeaRuntimeError::WrongArgumentCount);
    }
    match (values.get(0).unwrap(), values.get(1).unwrap()) {
        (Value::Integer(a), Value::Integer(b)) => Ok(Value::Boolean(a == b)),
        (Value::Floating(a), Value::Floating(b)) => Ok(Value::Boolean(a == b)),
        (_, _) => return Err(SarmeaRuntimeError::WrongArgumentType),
    }
}

pub fn less_than(values: &[Value]) -> Result<Value, SarmeaRuntimeError> {
    if values.len() != 2 {
        return Err(SarmeaRuntimeError::WrongArgumentCount);
    }
    match (values.get(0).unwrap(), values.get(1).unwrap()) {
        (Value::Integer(a), Value::Integer(b)) => Ok(Value::Boolean(a < b)),
        (Value::Floating(a), Value::Floating(b)) => Ok(Value::Boolean(a < b)),
        (_, _) => return Err(SarmeaRuntimeError::WrongArgumentType),
    }
}

pub fn greater_than(values: &[Value]) -> Result<Value, SarmeaRuntimeError> {
    if values.len() != 2 {
        return Err(SarmeaRuntimeError::WrongArgumentCount);
    }
    match (values.get(0).unwrap(), values.get(1).unwrap()) {
        (Value::Integer(a), Value::Integer(b)) => Ok(Value::Boolean(a > b)),
        (Value::Floating(a), Value::Floating(b)) => Ok(Value::Boolean(a > b)),
        (_, _) => return Err(SarmeaRuntimeError::WrongArgumentType),
    }
}

pub fn or(values: &[Value]) -> Result<Value, SarmeaRuntimeError> {
    if values.len() != 2 {
        return Err(SarmeaRuntimeError::WrongArgumentCount);
    }
    match (values.get(0).unwrap(), values.get(1).unwrap()) {
        (Value::Boolean(a), Value::Boolean(b)) => Ok(Value::Boolean(*a || *b)),
        (_, _) => return Err(SarmeaRuntimeError::WrongArgumentType),
    }
}

pub fn and(values: &[Value]) -> Result<Value, SarmeaRuntimeError> {
    if values.len() != 2 {
        return Err(SarmeaRuntimeError::WrongArgumentCount);
    }
    match (values.get(0).unwrap(), values.get(1).unwrap()) {
        (Value::Boolean(a), Value::Boolean(b)) => Ok(Value::Boolean(*a && *b)),
        (_, _) => return Err(SarmeaRuntimeError::WrongArgumentType),
    }
}

pub fn not(values: &[Value]) -> Result<Value, SarmeaRuntimeError> {
    if values.len() != 1 {
        return Err(SarmeaRuntimeError::WrongArgumentCount);
    }
    match values.get(0).unwrap() {
        Value::Boolean(a) => Ok(Value::Boolean(!*a)),
        _ => return Err(SarmeaRuntimeError::WrongArgumentType),
    }
}

pub fn id(values: &[Value]) -> Result<Value, SarmeaRuntimeError> {
    if values.len() != 1 {
        return Err(SarmeaRuntimeError::WrongArgumentCount);
    }
    return Ok(values[0].clone());
}

pub fn print(values: &[Value]) -> Result<Value, SarmeaRuntimeError> {
    if values.len() != 1 {
        return Err(SarmeaRuntimeError::WrongArgumentCount);
    }
    println!("{:?}", &values[0]);
    return Ok(Value::Function(SarmeaFunction::BuiltIn(id)));
}

pub fn concat(values: &[Value]) -> Result<Value, SarmeaRuntimeError> {
    if values.len() != 2 {
        return Err(SarmeaRuntimeError::WrongArgumentCount);
    }
    match &values[..2] {
        [Value::String(a), Value::String(b)] => return Ok(Value::String(a.clone() + &b)),
        [..] => return Err(SarmeaRuntimeError::WrongArgumentType),
    }
}

pub fn get_at(values: &[Value]) -> Result<Value, SarmeaRuntimeError> {
    if values.len() != 2 {
        return Err(SarmeaRuntimeError::WrongArgumentCount);
    }
    match &values[..2] {
        [Value::String(a), Value::Integer(b)] => return Ok(Value::String(char::to_string(&a.chars().nth(*b as usize).ok_or(SarmeaRuntimeError::WrongArgumentType)?))),
        [..] => return Err(SarmeaRuntimeError::WrongArgumentType),
    }
}

pub fn len(values: &[Value]) -> Result<Value, SarmeaRuntimeError> {
    if values.len() != 1 {
        return Err(SarmeaRuntimeError::WrongArgumentCount);
    }
    match &values[..1] {
        [Value::String(a)] => return Ok(Value::Integer(a.len() as i64)),
        [..] => return Err(SarmeaRuntimeError::WrongArgumentType),
    }
}

pub fn to_int(values: &[Value]) -> Result<Value, SarmeaRuntimeError> {
    if values.len() != 1 {
        return Err(SarmeaRuntimeError::WrongArgumentCount);
    }
    match &values[..1] {
        [Value::Integer(a)] => return Ok(Value::Integer(*a)),
        [Value::Floating(a)] => return Ok(Value::Integer(*a as i64)),
        [Value::Boolean(a)] => return Ok(Value::Integer(if *a { 1 } else { 0 })),
        [Value::String(a)] => return Ok(Value::Integer(a.parse::<i64>().map_err(|_| SarmeaRuntimeError::WrongArgumentType)?)),
        [..] => return Err(SarmeaRuntimeError::WrongArgumentType),
    }
}

pub fn to_float(values: &[Value]) -> Result<Value, SarmeaRuntimeError> {
    if values.len() != 1 {
        return Err(SarmeaRuntimeError::WrongArgumentCount);
    }
    match &values[..1] {
        [Value::Integer(a)] => return Ok(Value::Floating(*a as f64)),
        [Value::Floating(a)] => return Ok(Value::Floating(*a)),
        [Value::Boolean(a)] => return Ok(Value::Floating(if *a { 1.0 } else { 0.0 })),
        [Value::String(a)] => return Ok(Value::Floating(a.parse::<f64>().map_err(|_| SarmeaRuntimeError::WrongArgumentType)?)),
        [..] => return Err(SarmeaRuntimeError::WrongArgumentType),
    }
}

pub fn to_string(values: &[Value]) -> Result<Value, SarmeaRuntimeError> {
    if values.len() != 1 {
        return Err(SarmeaRuntimeError::WrongArgumentCount);
    }
    match &values[..1] {
        [Value::Integer(a)] => return Ok(Value::String(a.to_string())),
        [Value::Floating(a)] => return Ok(Value::String(a.to_string())),
        [Value::Boolean(a)] => return Ok(Value::String(if *a { "true".to_string() } else { "false".to_string() })),
        [Value::String(a)] => return Ok(Value::String(a.clone())),
        [..] => return Err(SarmeaRuntimeError::WrongArgumentType),
    }
}

pub fn to_boolean(values: &[Value]) -> Result<Value, SarmeaRuntimeError> {
    if values.len() != 1 {
        return Err(SarmeaRuntimeError::WrongArgumentCount);
    }
    match &values[..1] {
        [Value::Integer(a)] => return Ok(Value::Boolean(*a != 0)),
        [Value::Floating(a)] => return Ok(Value::Boolean(*a != 0.0)),
        [Value::Boolean(a)] => return Ok(Value::Boolean(*a)),
        [..] => return Err(SarmeaRuntimeError::WrongArgumentType),
    }
}

pub fn argv(values: &[Value]) -> Result<Value, SarmeaRuntimeError> {
    if values.len() != 1 {
        return Err(SarmeaRuntimeError::WrongArgumentCount);
    }
    match &values[..1] {
        [Value::Integer(a)] => return Ok(Value::String(args().nth(*a as usize).ok_or(SarmeaRuntimeError::WrongArgumentType)?)),
        [..] => return Err(SarmeaRuntimeError::WrongArgumentType),
    }
}
