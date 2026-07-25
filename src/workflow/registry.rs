use std::collections::HashMap;

use super::{
    PersistedData, PersistedState, Transition, WorkflowData, WorkflowError, WorkflowRunner,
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
    state: PersistedState,
    data: PersistedData,
    finished: bool,
}

impl PersistedWorkflow {
    pub fn new<S: WorkflowState, D: WorkflowData>(
        flow: String,
        state: S,
        data: D,
    ) -> Result<Self, WorkflowError> {
        Ok(Self {
            id: 0,
            flow,
            state: PersistedState::store(state)?,
            data: PersistedData::store(data)?,
            finished: false,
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
        let mut some_pending = false;
        for (id, flow) in self.store.iter_mut() {
            if flow.finished {
                println!("Flow {id} is finished, skipping");
                continue;
            }

            println!("\nFlow {id} is NOT finished, processing");
            let Some(runner) = self.registry.registry.get(&flow.flow) else {
                panic!("No runner registered for {}", flow.flow);
            };
            println!(
                "[.] Current state: {}, current data: {}, processing...",
                flow.state, flow.data
            );
            match runner.step(&flow.state, &flow.data) {
                Ok(Transition::State(next)) => {
                    println!("[+] Transition from state {} to {}", flow.state, next);
                    flow.state = next;
                }
                Ok(Transition::Data(new_data)) => {
                    println!("[+] Data updated from {} to {}", flow.data, new_data);
                    flow.data = new_data;
                }
                Ok(Transition::Both(next, new_data)) => {
                    println!(
                        "[+] State '{}' -> '{}', data: '{}' -> '{}'",
                        flow.state, next, flow.data, new_data
                    );
                    flow.state = next;
                    flow.data = new_data;
                }
                Ok(Transition::None) => {
                    println!("[-] State and data remain unchanged")
                }
                Ok(Transition::Final) => {
                    println!("[-] Reached final state, leaving...");
                    flow.finished = true;
                    continue;
                }
                Err(e) => {
                    println!("[!] Error processing {:?}", e)
                }
            }
            some_pending = true;
        }
        some_pending
    }
}
