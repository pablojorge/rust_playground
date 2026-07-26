use std::collections::HashMap;

use crate::workflow::{
    PersistedValue, PersistedWorkflow, WorkflowError, WorkflowParams, registry::Registrable,
};

pub trait Initializable {
    type Params: WorkflowParams;

    fn init(params: Self::Params) -> Result<PersistedWorkflow, WorkflowError>;
}

pub struct WorkflowRepo(HashMap<usize, (String, PersistedWorkflow)>);

impl WorkflowRepo {
    pub fn new() -> Self {
        Self(Default::default())
    }

    pub fn new_flow<P: WorkflowParams, W: Registrable + Initializable<Params = P>>(
        &mut self,
        params: P,
    ) -> Result<(), WorkflowError> {
        let key = W::get_key();
        let id = self.0.len();
        let flow = W::init(params)?;
        self.0.insert(id, (key, flow));
        Ok(())
    }

    pub fn get_pending(
        &mut self,
    ) -> impl Iterator<Item = (&usize, &mut (String, PersistedWorkflow))> {
        self.0
            .iter_mut()
            .filter(|(_, (_, flow))| flow.output.is_none())
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
pub enum TransitionLogEntry {
    State(PersistedValue, PersistedValue),
    Final(PersistedValue),
}

pub struct TransitionLog(HashMap<usize, Vec<TransitionLogEntry>>);

impl TransitionLog {
    pub fn new() -> Self {
        Self(Default::default())
    }

    pub fn append_log(&mut self, id: usize, log: TransitionLogEntry) {
        match self.0.get_mut(&id) {
            Some(vec) => {
                vec.push(log);
            }
            None => {
                self.0.insert(id, vec![log]);
            }
        };
    }

    pub fn dump_logs(&self, pretty: bool) -> Result<(), WorkflowError> {
        for (id, entries) in self.0.iter() {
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
