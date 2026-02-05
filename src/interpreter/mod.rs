mod functions;
mod scope_table;

use std::{cell::RefCell, rc::Rc};

use crate::{interpreter::scope_table::ScopeTable, structure::{Expression, NumericLiteral}};

type BuiltInFunction = fn(&[Value]) -> Result<Value, SarmeaRuntimeError>;

#[derive(Debug)]
pub enum SarmeaRuntimeError {
    WrongArgumentCount,
    WrongArgumentType,
    FirstExpressionNotIdentifier,
    IdentifierNotFound,
    EmptyExpressionList,
}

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

#[derive(Debug, Clone)]
pub struct UserFunction {
    top: Rc<Expression>,
    scope: Vec<String>,
}

fn evaluate_expression_list(list: &[Rc<Expression>], table: &mut ScopeTable) -> Result<Value, SarmeaRuntimeError> {
    if list.is_empty() {
        return Err(SarmeaRuntimeError::EmptyExpressionList);
    }

    if let Expression::Identifier(keyword) = &*list[0] && (keyword == "if") {
        if list.len() != 4 {
            return Err(SarmeaRuntimeError::WrongArgumentCount);
        }
        if let Value::Boolean(b) = evaluate(list[1].clone(), table)? {
            if b {
                return evaluate(list[2].clone(), table);
            } else {
                return evaluate(list[3].clone(), table);
            }
        } else {
            return Err(SarmeaRuntimeError::WrongArgumentType);
        }
    }

    if let Expression::Identifier(keyword) = &*list[0] && (keyword == "let") {
        if list.len() != 3 {
            return Err(SarmeaRuntimeError::WrongArgumentCount);
        }
        if let Expression::Identifier(identifier) = &*list[1] {
            let value: Value = evaluate(list[2].clone(), table)?;
            table.pop_scope();
            table.add(identifier.clone(), value.clone());
            table.push_scope();
            return Ok(Value::Function(SarmeaFunction::BuiltIn(functions::id)));
        } else {
            return Err(SarmeaRuntimeError::WrongArgumentType);
        }
    }

    if let Expression::Identifier(keyword) = &*list[0] && (keyword == "l") {
        if list.len() != 3 {
            return Err(SarmeaRuntimeError::WrongArgumentCount);
        }
        if let Expression::Identifier(name) = &*list[1] {
            return Ok(Value::Function(SarmeaFunction::User(UserFunction {
                top: list[2].clone(),
                scope: vec![name.clone()],
            })));
        } else if let Expression::ExpressionList(names) = &*list[1] {
            let mut parameters: Vec<String> = Vec::new();
            for name in names {
                if let Expression::Identifier(identifier) = &**name {
                    parameters.push(identifier.clone());
                }
            }
            return Ok(Value::Function(SarmeaFunction::User(UserFunction {
                top: list[2].clone(),
                scope: parameters,
            })));
        } else {
            return Err(SarmeaRuntimeError::WrongArgumentType);
        }
    }

    let head: Value = evaluate(list[0].clone(), table)?;
    if let Value::Function(func) = head {
        if list.len() == 1 {
            return Err(SarmeaRuntimeError::WrongArgumentCount);
        }
        match func {
            SarmeaFunction::BuiltIn(built_in) => {
                let mut arguments: Vec<Value> = Vec::new();
                for expression in &list[1..] {
                    arguments.push(evaluate(expression.clone(), table)?);
                }
                return built_in(&arguments);
            },
            SarmeaFunction::User(user_function) => {
                let mut arguments: Vec<Value> = Vec::new();
                for expression in &list[1..] {
                    arguments.push(evaluate(expression.clone(), table)?);
                }
                if arguments.len() != user_function.scope.len() {
                    return Err(SarmeaRuntimeError::WrongArgumentCount);
                }
                table.push_scope();
                for i in 0..user_function.scope.len() {
                    table.add(user_function.scope[i].clone(), arguments[i].clone());
                }
                let ret_value: Value = evaluate(user_function.top.clone(), table)?;
                table.pop_scope();
                return Ok(ret_value);
            }
        }
    } else if list.len() == 1 {
        return Ok(head);
    } else {
        return Err(SarmeaRuntimeError::FirstExpressionNotIdentifier);
    }
}

fn evaluate(expression: Rc<Expression>, table: &mut ScopeTable) -> Result<Value, SarmeaRuntimeError> {
    let result: Result<Value, SarmeaRuntimeError>;
    match &*expression {
        Expression::NumericLiteral(NumericLiteral::Integer(i)) => result = Ok(Value::Integer(*i)),
        Expression::NumericLiteral(NumericLiteral::Float(f)) => result = Ok(Value::Floating(*f)),
        Expression::StringLiteral(s) => result = Ok(Value::String(s.clone())),
        Expression::Identifier(identifier) => {
            let value: RefCell<Value> = table.retrieve(&identifier).ok_or(SarmeaRuntimeError::IdentifierNotFound)?;
            result = Ok(value.borrow().clone());
        },
        Expression::ExpressionList(list) => {
            table.push_scope();
            result = evaluate_expression_list(&list, table);
            table.pop_scope();
        },
    }
    return result;
}

pub fn interpret(expressions: Vec<Rc<Expression>>) -> Result<Vec<Value>, SarmeaRuntimeError> {
    let mut scope_table = ScopeTable::new();
    scope_table.push_scope();

    use crate::interpreter::functions::*;
    scope_table.add("+".to_string(), Value::Function(SarmeaFunction::BuiltIn(add)));
    scope_table.add("-".to_string(), Value::Function(SarmeaFunction::BuiltIn(subtract)));
    scope_table.add("*".to_string(), Value::Function(SarmeaFunction::BuiltIn(multiply)));
    scope_table.add("true".to_string(), Value::Boolean(true));
    scope_table.add("false".to_string(), Value::Boolean(false));
    scope_table.add("=".to_string(), Value::Function(SarmeaFunction::BuiltIn(equal)));
    scope_table.add("<".to_string(), Value::Function(SarmeaFunction::BuiltIn(less_than)));
    scope_table.add(">".to_string(), Value::Function(SarmeaFunction::BuiltIn(greater_than)));
    scope_table.add("&".to_string(), Value::Function(SarmeaFunction::BuiltIn(and)));
    scope_table.add("|".to_string(), Value::Function(SarmeaFunction::BuiltIn(or)));
    scope_table.add("~".to_string(), Value::Function(SarmeaFunction::BuiltIn(not)));
    scope_table.add(":".to_string(), Value::Function(SarmeaFunction::BuiltIn(id)));
    scope_table.add("!".to_string(), Value::Function(SarmeaFunction::BuiltIn(print)));
    scope_table.add("'+".to_string(), Value::Function(SarmeaFunction::BuiltIn(concat)));
    scope_table.add("'@".to_string(), Value::Function(SarmeaFunction::BuiltIn(get_at)));
    scope_table.add("len".to_string(), Value::Function(SarmeaFunction::BuiltIn(len)));

    scope_table.add(">int".to_string(), Value::Function(SarmeaFunction::BuiltIn(to_int)));
    scope_table.add(">float".to_string(), Value::Function(SarmeaFunction::BuiltIn(to_float)));
    scope_table.add(">string".to_string(), Value::Function(SarmeaFunction::BuiltIn(to_string)));
    scope_table.add(">bool".to_string(), Value::Function(SarmeaFunction::BuiltIn(to_boolean)));

    scope_table.add("cli_args".to_string(), Value::Function(SarmeaFunction::BuiltIn(argv)));

    let mut results: Vec<Value> = Vec::new();
    for expression in expressions {
        results.push(evaluate(expression.clone(), &mut scope_table)?);
    }
    return Ok(results);
}
