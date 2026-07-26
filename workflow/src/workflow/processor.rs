use crate::workflow::{
    Transition, WorkflowError,
    persistence::{TransitionLog, TransitionLogEntry, WorkflowRepo},
    registry::RunnerRegistry,
};

pub struct WorkflowsProcessor {
    registry: RunnerRegistry,
    repository: WorkflowRepo,
    transition_log: TransitionLog,
}

impl WorkflowsProcessor {
    pub fn new(registry: RunnerRegistry, repository: WorkflowRepo) -> Self {
        Self {
            registry,
            repository,
            transition_log: TransitionLog::new(),
        }
    }

    // Return true if there's at least one pending item
    pub fn process(&mut self) -> bool {
        let mut some_processed = false;

        for (id, (key, flow)) in self.repository.get_pending() {
            some_processed = true;

            let Some(runner) = self.registry.get_runner(key.as_str()) else {
                panic!("No runner registered for {}", key);
            };

            match flow.step(runner.as_ref()) {
                Ok(Transition::None) => {}
                Ok(Transition::Next(next_state)) => {
                    self.transition_log.append_log(
                        *id,
                        TransitionLogEntry::State(flow.state.clone(), next_state.clone()),
                    );
                    flow.state = next_state;
                }
                Ok(Transition::Final(output)) => {
                    self.transition_log
                        .append_log(*id, TransitionLogEntry::Final(output.clone()));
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
        self.transition_log.dump_logs(pretty)
    }
}
