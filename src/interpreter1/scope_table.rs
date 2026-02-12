use std::{cell::RefCell, collections::HashMap};

use crate::interpreter1::Value;

pub struct ScopeTable {
    scopes: Vec<HashMap<String, RefCell<Value>>>,
}

impl ScopeTable {
    pub fn new() -> ScopeTable {
        return ScopeTable {
            scopes: Vec::new(),
        }
    }

    pub fn add(&mut self, identifier: String, value: Value) -> () {
        self.scopes.last_mut().unwrap().insert(identifier, RefCell::new(value));
    }

    pub fn retrieve(&mut self, identifier: &str) -> Option<RefCell<Value>> {
        for scope in self.scopes.iter().rev() {
            if let Some(value) = scope.get(identifier) {
                return Some(value.clone());
            }
        }
        return None;
    }

    pub fn push_scope(&mut self) -> () {
        self.scopes.push(HashMap::new());
    }

    pub fn pop_scope(&mut self) -> () {
        self.scopes.pop();
    }
}
