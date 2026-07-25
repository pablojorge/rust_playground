use super::{
    PersistedValue, Transition, WorkflowData, WorkflowError, WorkflowParams, WorkflowRunner,
    WorkflowState,
};

#[derive(serde::Serialize, serde::Deserialize, Default)]
pub struct NestedFlow {
    pub params: PersistedValue,
    pub state: PersistedValue,
    pub data: PersistedValue,
}

pub enum NestedTransition<O> {
    Next(NestedFlow),
    None,
    Final(O),
}

impl NestedFlow {
    pub fn new<P: WorkflowParams, S: WorkflowState, D: WorkflowData>(
        params: P,
        state: S,
        data: D,
    ) -> Result<Self, WorkflowError> {
        Ok(Self {
            params: PersistedValue::store(params)?,
            state: PersistedValue::store(state)?,
            data: PersistedValue::store(data)?,
        })
    }

    pub fn step<O: WorkflowData>(
        &self,
        runner: &dyn WorkflowRunner,
    ) -> Result<NestedTransition<O>, WorkflowError> {
        match runner.step(&self.params, &self.state, &self.data) {
            Err(e) => Err(e),
            Ok(transition) => Ok(match transition {
                Transition::State(state) => NestedTransition::Next(NestedFlow {
                    params: self.params.clone(),
                    state: state,
                    data: self.data.clone(),
                }),
                Transition::Data(data) => NestedTransition::Next(NestedFlow {
                    params: self.params.clone(),
                    state: self.state.clone(),
                    data: data,
                }),
                Transition::Both(state, data) => NestedTransition::Next(NestedFlow {
                    params: self.params.clone(),
                    state: state,
                    data: data,
                }),
                Transition::None => NestedTransition::None,
                Transition::Final(output) => NestedTransition::Final(output.load()?),
            }),
        }
    }
}
