use std::collections::HashMap;

use crate::workflow::{Runnable, WorkflowRunner};

pub trait Registrable: Runnable {
    fn get_key() -> String;
}

pub struct RunnerRegistry(HashMap<String, Box<dyn WorkflowRunner>>);

impl RunnerRegistry {
    pub fn new() -> Self {
        Self(Default::default())
    }

    pub fn get_runner(&self, key: &str) -> Option<&Box<dyn WorkflowRunner>> {
        self.0.get(key)
    }

    pub fn register<W: Registrable>(&mut self) {
        self.0.insert(W::get_key(), W::runner());
    }
}
