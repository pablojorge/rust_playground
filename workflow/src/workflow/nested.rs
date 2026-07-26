use crate::workflow::{
    PersistedWorkflow, Transition, WorkflowError, WorkflowOutput, WorkflowParams, WorkflowRunner,
    WorkflowState,
};

#[derive(serde::Serialize, serde::Deserialize, Clone)]
pub struct NestedWorkflow(PersistedWorkflow);

pub enum NestedTransition<Output: WorkflowOutput> {
    None,
    Pending(NestedWorkflow),
    Done(Output),
}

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
    ) -> Result<NestedTransition<O>, WorkflowError> {
        Ok(match self.0.step(runner)? {
            Transition::None => NestedTransition::None,
            Transition::Next(next_state) => NestedTransition::Pending(Self(PersistedWorkflow {
                params: self.0.params.clone(),
                state: next_state,
                output: self.0.output.clone(),
            })),
            Transition::Final(output) => NestedTransition::Done(output.load()?),
        })
    }
}
