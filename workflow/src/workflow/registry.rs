use std::{cell::RefCell, collections::HashMap};

use crate::workflow::{
    PersistedValue, PersistedWorkflow, Runnable, Transition, WorkflowError, WorkflowRunner,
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

#[derive(serde::Serialize, serde::Deserialize)]
pub enum TransitionLog {
    State {
        prev: PersistedValue,
        new: PersistedValue,
    },
    Final {
        output: PersistedValue,
    },
}

pub struct Repository {
    workflows: RefCell<HashMap<usize, (String, PersistedWorkflow)>>,
    log: RefCell<HashMap<usize, Vec<TransitionLog>>>,
}

impl Repository {
    pub fn new() -> Self {
        Self {
            workflows: Default::default(),
            log: Default::default(),
        }
    }

    pub fn add<W: Registrable>(&self, flow: PersistedWorkflow) {
        let key = W::get_key();
        let mut workflows = self.workflows.borrow_mut();
        let id = workflows.len();
        workflows.insert(id, (key, flow));
    }

    fn get_workflows(&self) -> std::cell::RefMut<'_, HashMap<usize, (String, PersistedWorkflow)>> {
        self.workflows.borrow_mut()
    }

    fn append_log(&self, id: usize, log: TransitionLog) {
        let mut entries = self.log.borrow_mut();
        match entries.get_mut(&id) {
            Some(vec) => {
                vec.push(log);
            }
            None => {
                entries.insert(id, vec![log]);
            }
        };
    }

    pub fn get_logs(&self) -> std::cell::Ref<'_, HashMap<usize, Vec<TransitionLog>>> {
        self.log.borrow()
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

        let mut workflows = self.repository.get_workflows();
        let pending = workflows
            .iter_mut()
            .filter(|(_, (_, flow))| flow.output.is_none());

        for (id, (key, flow)) in pending {
            some_processed = true;

            let Some(runner) = self.registry.registry.get(key.as_str()) else {
                panic!("No runner registered for {}", key);
            };

            match flow.step(runner.as_ref()) {
                Ok(Transition::None) => {}
                Ok(Transition::Next(next_state)) => {
                    self.repository.append_log(
                        *id,
                        TransitionLog::State {
                            prev: flow.state.clone(),
                            new: next_state.clone(),
                        },
                    );
                    flow.state = next_state;
                }
                Ok(Transition::Final(output)) => {
                    self.repository.append_log(
                        *id,
                        TransitionLog::Final {
                            output: output.clone(),
                        },
                    );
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

    pub fn dump_logs(&self, pretty: bool) -> Result<(), WorkflowError> {
        let logs = self.repository.get_logs();

        for (id, entries) in logs.iter() {
            println!("Transitions for {id}:");
            for entry in entries.iter() {
                if pretty {
                    println!(" - {}", serde_json::to_string_pretty(entry)?);
                } else {
                    println!(" - {}", serde_json::to_string(entry)?);
                }
            }
        }

        Ok(())
    }
}
