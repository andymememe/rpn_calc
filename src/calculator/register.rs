use std::{collections::HashMap};

use bigdecimal::BigDecimal;

#[derive(Default)]
pub struct Register {
    pub vars: HashMap<String, BigDecimal>,
    pub var_list: Vec<String>
}

impl Register {
    pub fn store(&mut self, var_name: String, x: BigDecimal) {
        let result = self.vars.insert(var_name.clone(), x);
        if result.is_none() {
            self.var_list.push(var_name);
        }
    }

    pub fn recall(&self, var_name: String) -> Result<&BigDecimal, String> {
       self.vars.get(&var_name).ok_or_else(|| format!("Variable '{}' not found", var_name))
    } 

    pub fn clear(&mut self) {
        self.vars.clear();
        self.var_list.clear();
    }
}