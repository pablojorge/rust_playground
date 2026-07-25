use std::collections::HashMap;

use super::{
    PersistedValue, Transition, WorkflowData, WorkflowError, WorkflowParams, WorkflowRunner,
    WorkflowState,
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
    data: PersistedValue,
    output: Option<PersistedValue>,
}

impl PersistedWorkflow {
    pub fn new<P: WorkflowParams, S: WorkflowState, D: WorkflowData>(
        params: P,
        state: S,
        data: D,
    ) -> Result<Self, WorkflowError> {
        Ok(Self {
            params: PersistedValue::store(params)?,
            state: PersistedValue::store(state)?,
            data: PersistedValue::store(data)?,
            output: None,
        })
    }

    pub fn with_state<S: WorkflowState>(self, state: S) -> Result<Self, WorkflowError> {
        Ok(Self {
            state: PersistedValue::store(state)?,
            ..self
        })
    }

    pub fn with_data<D: WorkflowData>(self, data: D) -> Result<Self, WorkflowError> {
        Ok(Self {
            data: PersistedValue::store(data)?,
            ..self
        })
    }

    pub fn step(
        &self,
        runner: &dyn WorkflowRunner,
    ) -> Result<Transition<PersistedValue, PersistedValue, PersistedValue>, WorkflowError> {
        let transition = runner.step(&self.params, &self.state, &self.data);

        match &transition {
            Ok(Transition::State(next_state)) => {
                println!("[+] Transition from state {} to {}", self.state, next_state);
            }
            Ok(Transition::Data(new_data)) => {
                println!("[+] Data updated from {} to {}", self.data, new_data);
            }
            Ok(Transition::Both(next_state, new_data)) => {
                println!("[+] Transition from state {} to {}", self.state, next_state);
                println!("[+] Data updated from {} to {}", self.data, new_data);
            }
            Ok(Transition::None) => {
                println!("[-] State and data remain unchanged")
            }
            Ok(Transition::Final(output)) => {
                println!("[-] Obtained output: {output}");
            }
            Err(e) => {
                println!("[!] Error processing {:?}", e)
            }
        }

        transition
    }
}

pub enum PersistedTransition<O> {
    Next(PersistedWorkflow),
    None,
    Final(O),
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

            println!("\nFlow {id} is NOT finished, processing");
            let Some(runner) = self.registry.registry.get(key.as_str()) else {
                panic!("No runner registered for {}", key);
            };
            println!("[.] Params: {}, processing...", flow.params);
            match flow.step(runner.as_ref()) {
                Ok(Transition::State(next_state)) => {
                    flow.state = next_state;
                }
                Ok(Transition::Data(new_data)) => {
                    flow.data = new_data;
                }
                Ok(Transition::Both(next_state, new_data)) => {
                    flow.state = next_state;
                    flow.data = new_data;
                }
                Ok(Transition::None) => {}
                Ok(Transition::Final(output)) => match PersistedValue::store(output) {
                    Ok(stored) => flow.output = Some(stored),
                    Err(e) => {
                        println!("[!] Error storing output: {:?}", e);
                    }
                },
                Err(e) => {
                    println!("[!] Error processing {:?}", e)
                }
            }
        }

        true
    }
}
