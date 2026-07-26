use std::collections::HashMap;

use crate::workflow::WorkflowOutput;

use super::{
    PersistedValue, Transition, WorkflowError, WorkflowParams, WorkflowRunner, WorkflowState,
};

pub struct RunnerRegistry {
    registry: HashMap<String, Box<dyn WorkflowRunner>>,
}

impl RunnerRegistry {
    pub fn new() -> Self {
        Self {
            registry: Default::default(),
        }
    }

    pub fn register(&mut self, flow: &str, runner: Box<dyn WorkflowRunner>) {
        self.registry.insert(flow.to_string(), runner);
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

pub struct WorkflowsProcessor {
    registry: RunnerRegistry,
    store: HashMap<u32, (String, PersistedWorkflow)>,
}

impl WorkflowsProcessor {
    pub fn new(registry: RunnerRegistry) -> Self {
        Self {
            registry,
            store: Default::default(),
        }
    }

    pub fn add(&mut self, id: u32, key: String, flow: PersistedWorkflow) {
        self.store.insert(id, (key, flow));
    }

    // Return true if there's at least one pending item
    pub fn process(&mut self) -> bool {
        if self
            .store
            .iter()
            .all(|(_, (_, flow))| flow.output.is_some())
        {
            return false;
        }

        for (id, (key, flow)) in self.store.iter_mut() {
            if flow.output.is_some() {
                println!("Flow {id} is finished, skipping");
                continue;
            }

            // println!("\nFlow {id} is NOT finished, processing");

            let Some(runner) = self.registry.registry.get(key.as_str()) else {
                panic!("No runner registered for {}", key);
            };

            // println!("[.] Params: {}, processing...", flow.params);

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

        true
    }
}
