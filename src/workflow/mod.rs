use std::{fmt::Display, marker::PhantomData};

use serde::{Deserialize, Serialize};

pub mod nested;
pub mod registry;

pub enum Transition<S, D, O> {
    State(S),
    Data(D),
    Both(S, D),
    None,
    Final(O),
}

#[derive(Debug, thiserror::Error)]
pub enum WorkflowError {
    #[error("Anyhow error: {0}")]
    Anyhow(#[from] anyhow::Error),
    #[error("Json serialization error")]
    Json(#[from] serde_json::error::Error),
}

pub trait WorkflowParams: serde::Serialize + serde::de::DeserializeOwned {}
impl<T> WorkflowParams for T where T: serde::Serialize + serde::de::DeserializeOwned {}

pub trait WorkflowState: serde::Serialize + serde::de::DeserializeOwned {}
impl<T> WorkflowState for T where T: serde::Serialize + serde::de::DeserializeOwned {}

pub trait WorkflowData: serde::Serialize + serde::de::DeserializeOwned {}
impl<T> WorkflowData for T where T: serde::Serialize + serde::de::DeserializeOwned {}

pub trait WorkflowOutput: serde::Serialize + serde::de::DeserializeOwned {}
impl<T> WorkflowOutput for T where T: serde::Serialize + serde::de::DeserializeOwned {}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct PersistedValue(serde_json::Value);

impl PersistedValue {
    fn store<S: WorkflowData>(data: S) -> Result<Self, WorkflowError> {
        Ok(Self(serde_json::to_value(data)?))
    }

    fn load<S: WorkflowData>(&self) -> Result<S, WorkflowError> {
        Ok(serde_json::from_value(self.0.clone())?)
    }
}

impl Display for PersistedValue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

pub trait Workflow {
    type Params: WorkflowParams;
    type State: WorkflowState;
    type Data: WorkflowData;
    type Output: WorkflowOutput;
    type Error: Into<WorkflowError>;

    fn new(params: Self::Params) -> Result<Self, Self::Error>
    where
        Self: Sized;

    fn step(
        &self,
        state: &Self::State,
        data: &Self::Data,
    ) -> Result<Transition<Self::State, Self::Data, Self::Output>, Self::Error>;
}

pub trait WorkflowRunner {
    fn step(
        &self,
        params: &PersistedValue,
        state: &PersistedValue,
        data: &PersistedValue,
    ) -> Result<Transition<PersistedValue, PersistedValue, PersistedValue>, WorkflowError>;
}

struct GenericRunner<
    P: WorkflowParams,
    S: WorkflowState,
    D: WorkflowData,
    O: WorkflowOutput,
    E: Into<WorkflowError>,
    W: Workflow<State = S, Data = D, Error = E>,
> {
    _params: PhantomData<P>,
    _state: PhantomData<S>,
    _output: PhantomData<O>,
    _data: PhantomData<D>,
    _err: PhantomData<E>,
    _workflow: PhantomData<W>,
}

impl<
    P: WorkflowParams,
    S: WorkflowState,
    D: WorkflowData,
    O: WorkflowOutput,
    E: Into<WorkflowError>,
    W: Workflow<State = S, Data = D, Error = E>,
> GenericRunner<P, S, D, O, E, W>
{
    fn new() -> Self {
        Self {
            _params: PhantomData,
            _state: PhantomData,
            _output: PhantomData,
            _data: PhantomData,
            _err: PhantomData,
            _workflow: PhantomData,
        }
    }
}

impl<P, S, D, O, E, W> WorkflowRunner for GenericRunner<P, S, D, O, E, W>
where
    P: WorkflowParams,
    S: WorkflowState,
    D: WorkflowData,
    O: WorkflowOutput,
    E: Into<WorkflowError>,
    W: Workflow<Params = P, State = S, Data = D, Output = O, Error = E>,
{
    fn step(
        &self,
        params: &PersistedValue,
        state: &PersistedValue,
        data: &PersistedValue,
    ) -> Result<Transition<PersistedValue, PersistedValue, PersistedValue>, WorkflowError> {
        // Deserialize state and data
        let params: P = params.load()?;
        let state: S = state.load()?;
        let data: D = data.load()?;

        // Instantiate and run:
        let workflow = W::new(params).map_err(|e| e.into())?;
        let result = workflow.step(&state, &data).map_err(|e| e.into())?;

        // Translate outcome:
        match result {
            Transition::State(s) => Ok(Transition::State(PersistedValue::store(s)?)),
            Transition::Data(d) => Ok(Transition::Data(PersistedValue::store(d)?)),
            Transition::Both(s, d) => Ok(Transition::Both(
                PersistedValue::store(s)?,
                PersistedValue::store(d)?,
            )),
            Transition::None => Ok(Transition::None),
            Transition::Final(o) => Ok(Transition::Final(PersistedValue::store(o)?)),
        }
    }
}

pub fn build_runner<'a, W: Workflow + 'a>() -> Box<dyn WorkflowRunner + 'a> {
    Box::new(GenericRunner::<_, _, _, _, _, W>::new())
}
