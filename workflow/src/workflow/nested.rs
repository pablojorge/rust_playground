use std::marker::PhantomData;

use crate::workflow::{
    PersistedWorkflow, Runnable, Transition, WorkflowError, WorkflowOutput, WorkflowParams,
    WorkflowState,
};

#[derive(serde::Serialize, serde::Deserialize, Clone)]
pub struct NestedWorkflow<R: Runnable>(PersistedWorkflow, PhantomData<R>);

impl<R: Runnable> NestedWorkflow<R> {
    pub fn new<P: WorkflowParams, S: WorkflowState>(
        params: P,
        state: S,
    ) -> Result<Self, WorkflowError> {
        Ok(Self(PersistedWorkflow::new(params, state)?, PhantomData))
    }

    pub fn step<O: WorkflowOutput>(
        &self,
    ) -> Result<Transition<NestedWorkflow<R>, O>, WorkflowError> {
        Ok(match self.0.step(R::runner().as_ref())? {
            Transition::None => Transition::None,
            Transition::Next(next_state) => Transition::Next(Self(
                PersistedWorkflow {
                    params: self.0.params.clone(),
                    state: next_state,
                    output: self.0.output.clone(),
                },
                PhantomData,
            )),
            Transition::Final(output) => Transition::Final(output.load()?),
        })
    }
}
