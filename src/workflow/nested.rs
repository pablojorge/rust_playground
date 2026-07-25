use super::{
    PersistedData, PersistedState, Transition, WorkflowData, WorkflowError, WorkflowRunner,
    WorkflowState,
};

#[derive(serde::Serialize, serde::Deserialize, Default)]
pub struct NestedFlow {
    pub state: PersistedState,
    pub data: PersistedData,
}

pub enum NestedTransition {
    Next(NestedFlow),
    None,
    Final,
}

impl NestedFlow {
    pub fn new<S: WorkflowState, D: WorkflowData>(
        state: S,
        data: D,
    ) -> Result<Self, WorkflowError> {
        Ok(Self {
            state: PersistedState::store(state)?,
            data: PersistedData::store(data)?,
        })
    }

    pub fn step(&self, runner: &dyn WorkflowRunner) -> Result<NestedTransition, WorkflowError> {
        match runner.step(&self.state, &self.data) {
            Err(e) => Err(e),
            Ok(transition) => Ok(match transition {
                Transition::State(state) => NestedTransition::Next(NestedFlow {
                    state: state,
                    data: self.data.clone(),
                }),
                Transition::Data(data) => NestedTransition::Next(NestedFlow {
                    state: self.state.clone(),
                    data: data,
                }),
                Transition::Both(state, data) => NestedTransition::Next(NestedFlow {
                    state: state,
                    data: data,
                }),
                Transition::None => NestedTransition::None,
                Transition::Final => NestedTransition::Final,
            }),
        }
    }
}
