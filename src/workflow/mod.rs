use std::{fmt::Display, marker::PhantomData};

use serde::{Deserialize, Serialize};

pub mod nested;
pub mod registry;

pub enum Transition<S, D> {
    State(S),
    Data(D),
    Both(S, D),
    None,
    Final,
}

#[derive(Debug, thiserror::Error)]
pub enum WorkflowError {
    #[error("Anyhow error: {0}")]
    Anyhow(#[from] anyhow::Error),
    #[error("Json serialization error")]
    Json(#[from] serde_json::error::Error),
}

pub trait WorkflowState: serde::Serialize + serde::de::DeserializeOwned {}
impl<T> WorkflowState for T where T: serde::Serialize + serde::de::DeserializeOwned {}

pub trait WorkflowData: serde::Serialize + serde::de::DeserializeOwned {}
impl<T> WorkflowData for T where T: serde::Serialize + serde::de::DeserializeOwned {}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct PersistedState(serde_json::Value);

impl PersistedState {
    fn store<S: WorkflowState>(state: S) -> Result<Self, WorkflowError> {
        Ok(Self(serde_json::to_value(state)?))
    }

    fn load<S: WorkflowState>(&self) -> Result<S, WorkflowError> {
        Ok(serde_json::from_value(self.0.clone())?)
    }
}

impl Display for PersistedState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct PersistedData(serde_json::Value);

impl PersistedData {
    fn store<S: WorkflowData>(data: S) -> Result<Self, WorkflowError> {
        Ok(Self(serde_json::to_value(data)?))
    }

    fn load<S: WorkflowData>(&self) -> Result<S, WorkflowError> {
        Ok(serde_json::from_value(self.0.clone())?)
    }
}

impl Display for PersistedData {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

pub trait Workflow {
    type State: WorkflowState;
    type Data: WorkflowData;
    type Error: Into<WorkflowError>;

    fn new() -> Self;

    fn step(
        &self,
        state: &Self::State,
        data: &Self::Data,
    ) -> Result<Transition<Self::State, Self::Data>, Self::Error>;
}

pub trait WorkflowRunner {
    fn step(
        &self,
        state: &PersistedState,
        data: &PersistedData,
    ) -> Result<Transition<PersistedState, PersistedData>, WorkflowError>;
}

struct GenericRunner<
    S: WorkflowState,
    D: WorkflowData,
    E: Into<WorkflowError>,
    W: Workflow<State = S, Data = D, Error = E>,
> {
    _state: PhantomData<S>,
    _data: PhantomData<D>,
    _err: PhantomData<E>,
    _workflow: PhantomData<W>,
}

impl<
    S: WorkflowState,
    D: WorkflowData,
    E: Into<WorkflowError>,
    W: Workflow<State = S, Data = D, Error = E>,
> GenericRunner<S, D, E, W>
{
    fn new() -> Self {
        Self {
            _state: PhantomData,
            _data: PhantomData,
            _err: PhantomData,
            _workflow: PhantomData,
        }
    }
}

impl<S, D, E, W> WorkflowRunner for GenericRunner<S, D, E, W>
where
    S: WorkflowState,
    D: WorkflowData,
    E: Into<WorkflowError>,
    W: Workflow<State = S, Data = D, Error = E>,
{
    fn step(
        &self,
        state: &PersistedState,
        data: &PersistedData,
    ) -> Result<Transition<PersistedState, PersistedData>, WorkflowError> {
        // Deserialize state and data
        let state: S = state.load()?;
        let data: D = data.load()?;

        // Instantiate and run:
        let workflow = W::new();
        let result = workflow.step(&state, &data).map_err(|e| e.into())?;

        // Translate outcome:
        match result {
            Transition::State(s) => Ok(Transition::State(PersistedState::store(s)?)),
            Transition::Data(d) => Ok(Transition::Data(PersistedData::store(d)?)),
            Transition::Both(s, d) => Ok(Transition::Both(
                PersistedState::store(s)?,
                PersistedData::store(d)?,
            )),
            Transition::None => Ok(Transition::None),
            Transition::Final => Ok(Transition::Final),
        }
    }
}

pub fn build_runner<'a, W: Workflow + 'a>() -> Box<dyn WorkflowRunner + 'a> {
    Box::new(GenericRunner::<_, _, _, W>::new())
}
