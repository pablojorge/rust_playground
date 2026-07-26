use std::collections::HashMap;

use crate::workflow::{Runnable, WorkflowOutput};

use super::{
    PersistedValue, Transition, WorkflowError, WorkflowParams, WorkflowRunner, WorkflowState,
};

pub trait Registrable: Runnable {
    fn get_key() -> String;
}

pub struct RunnerRegistry {
    registry: HashMap<String, Box<dyn WorkflowRunner>>,
}

impl RunnerRegistry {
    pub fn new() -> Self {
        Self {
            registry: Default::default(),
        }
    }

    pub fn register<W: Registrable>(&mut self) {
        self.registry.insert(W::get_key(), W::runner());
    }
}

#[derive(serde::Serialize, serde::Deserialize, Clone)]
pub struct PersistedWorkflow {
    params: PersistedValue,
    state: PersistedValue,
    output: Option<PersistedValue>,
}

impl PersistedWorkflow {
    pub fn new<P: WorkflowParams, S: WorkflowState>(
        params: P,
        state: S,
    ) -> Result<Self, WorkflowError> {
        Ok(Self {
            params: PersistedValue::store(params)?,
            state: PersistedValue::store(state)?,
            output: None,
        })
    }

    pub fn step(
        &self,
        runner: &dyn WorkflowRunner,
    ) -> Result<Transition<PersistedValue, PersistedValue>, WorkflowError> {
        runner.step(&self.params, &self.state)
    }
}

#[derive(serde::Serialize, serde::Deserialize, Clone)]
pub struct NestedWorkflow(PersistedWorkflow);

impl NestedWorkflow {
    pub fn new<P: WorkflowParams, S: WorkflowState>(
        params: P,
        state: S,
    ) -> Result<Self, WorkflowError> {
        Ok(Self(PersistedWorkflow::new(params, state)?))
    }

    pub fn step<O: WorkflowOutput>(
        &self,
        runner: &dyn WorkflowRunner,
    ) -> Result<Transition<Self, O>, WorkflowError> {
        Ok(match self.0.step(runner)? {
            Transition::None => Transition::None,
            Transition::Next(next_state) => Transition::Next(Self(PersistedWorkflow {
                params: self.0.params.clone(),
                state: next_state,
                output: self.0.output.clone(),
            })),
            Transition::Final(output) => Transition::Final(output.load()?),
        })
    }
}

pub struct Repository {
    workflows: HashMap<usize, (String, PersistedWorkflow)>,
}

impl Repository {
    pub fn new() -> Self {
        Self {
            workflows: Default::default(),
        }
    }

    pub fn add<W: Registrable>(&mut self, flow: PersistedWorkflow) {
        let key = W::get_key();
        let id = self.workflows.len();
        self.workflows.insert(id, (key, flow));
    }

    fn get_pending(&mut self) -> impl Iterator<Item = (&usize, &mut (String, PersistedWorkflow))> {
        self.workflows
            .iter_mut()
            .filter(|(_, (_, flow))| flow.output.is_none())
    }
}

pub struct WorkflowsProcessor {
    registry: RunnerRegistry,
    repository: Repository,
}

impl WorkflowsProcessor {
    pub fn new(registry: RunnerRegistry, repository: Repository) -> Self {
        Self {
            registry,
            repository,
        }
    }

    // Return true if there's at least one pending item
    pub fn process(&mut self) -> bool {
        let mut some_processed = false;

        for (_, (key, flow)) in self.repository.get_pending() {
            some_processed = true;

            let Some(runner) = self.registry.registry.get(key.as_str()) else {
                panic!("No runner registered for {}", key);
            };

            match flow.step(runner.as_ref()) {
                Ok(Transition::None) => {}
                Ok(Transition::Next(next_state)) => {
                    flow.state = next_state;
                }
                Ok(Transition::Final(output)) => {
                    flow.output = Some(output);
                }
                Err(e) => {
                    println!("[!] Error processing {:?}", e)
                }
            }
            println!("----");
        }

        some_processed
    }
}
