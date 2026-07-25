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

pub struct PersistedWorkflow {
    id: u32,
    flow: String,
    params: PersistedValue,
    state: PersistedValue,
    data: PersistedValue,
    output: Option<PersistedValue>,
}

impl PersistedWorkflow {
    pub fn new<P: WorkflowParams, S: WorkflowState, D: WorkflowData>(
        flow: String,
        params: P,
        state: S,
        data: D,
    ) -> Result<Self, WorkflowError> {
        Ok(Self {
            id: 0,
            flow,
            params: PersistedValue::store(params)?,
            state: PersistedValue::store(state)?,
            data: PersistedValue::store(data)?,
            output: None,
        })
    }
}

pub struct WorkflowsProcessor {
    registry: RunnerRegistry,
    store: HashMap<u32, PersistedWorkflow>,
}

impl WorkflowsProcessor {
    pub fn new(registry: RunnerRegistry) -> Self {
        Self {
            registry,
            store: Default::default(),
        }
    }

    pub fn add(&mut self, flow: PersistedWorkflow) {
        self.store.insert(flow.id, flow);
    }

    // Return true if there's at least one pending item
    pub fn process(&mut self) -> bool {
        if self.store.iter().all(|(_, flow)| flow.output.is_some()) {
            return false;
        }

        for (id, flow) in self.store.iter_mut() {
            if flow.output.is_some() {
                println!("Flow {id} is finished, skipping");
                continue;
            }

            println!("\nFlow {id} is NOT finished, processing");
            let Some(runner) = self.registry.registry.get(&flow.flow) else {
                panic!("No runner registered for {}", flow.flow);
            };
            println!("[.] Params: {}, processing...", flow.params);
            match runner.step(&flow.params, &flow.state, &flow.data) {
                Ok(Transition::State(next_state)) => {
                    println!("[+] Transition from state {} to {}", flow.state, next_state);
                    flow.state = next_state;
                }
                Ok(Transition::Data(new_data)) => {
                    println!("[+] Data updated from {} to {}", flow.data, new_data);
                    flow.data = new_data;
                }
                Ok(Transition::Both(next_state, new_data)) => {
                    println!("[+] Transition from state {} to {}", flow.state, next_state);
                    println!("[+] Data updated from {} to {}", flow.data, new_data);
                    flow.state = next_state;
                    flow.data = new_data;
                }
                Ok(Transition::None) => {
                    println!("[-] State and data remain unchanged")
                }
                Ok(Transition::Final(output)) => {
                    println!("[-] Reached final state, leaving...");
                    match PersistedValue::store(output) {
                        Ok(stored) => flow.output = Some(stored),
                        Err(e) => {
                            println!("[!] Error storing output: {:?}", e);
                        }
                    }
                }
                Err(e) => {
                    println!("[!] Error processing {:?}", e)
                }
            }
        }

        true
    }
}
