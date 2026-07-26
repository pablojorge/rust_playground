use std::{fmt::Display, marker::PhantomData};

use serde::{Deserialize, Serialize};

pub mod nested;
pub mod persistence;
pub mod processor;
pub mod registry;

pub enum Transition<S, O> {
    None,
    Next(S),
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

pub trait WorkflowOutput: serde::Serialize + serde::de::DeserializeOwned {}
impl<T> WorkflowOutput for T where T: serde::Serialize + serde::de::DeserializeOwned {}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct PersistedValue(serde_json::Value);

impl PersistedValue {
    fn store<S: serde::Serialize>(data: S) -> Result<Self, WorkflowError> {
        Ok(Self(serde_json::to_value(data)?))
    }

    fn load<S: serde::de::DeserializeOwned>(&self) -> Result<S, WorkflowError> {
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
    type Output: WorkflowOutput;
    type Error: Into<WorkflowError>;

    fn load(params: Self::Params) -> Result<Self, Self::Error>
    where
        Self: Sized;

    fn step(
        &self,
        state: &Self::State,
    ) -> Result<Transition<Self::State, Self::Output>, Self::Error>;
}

pub trait WorkflowRunner {
    fn step(
        &self,
        params: &PersistedValue,
        state: &PersistedValue,
    ) -> Result<Transition<PersistedValue, PersistedValue>, WorkflowError>;
}

#[derive(serde::Serialize, serde::Deserialize, Clone)]
pub struct PersistedWorkflow {
    params: PersistedValue,
    state: PersistedValue,
    output: Option<PersistedValue>,
}

impl PersistedWorkflow {
    pub fn new<P: WorkflowParams, S: WorkflowState>(
        params: P,
        state: S,
    ) -> Result<Self, WorkflowError> {
        Ok(Self {
            params: PersistedValue::store(params)?,
            state: PersistedValue::store(state)?,
            output: None,
        })
    }

    pub fn step(
        &self,
        runner: &dyn WorkflowRunner,
    ) -> Result<Transition<PersistedValue, PersistedValue>, WorkflowError> {
        runner.step(&self.params, &self.state)
    }
}

struct PersistedRunner<
    P: WorkflowParams,
    S: WorkflowState,
    O: WorkflowOutput,
    E: Into<WorkflowError>,
    W: Workflow<State = S, Error = E>,
> {
    _params: PhantomData<P>,
    _state: PhantomData<S>,
    _output: PhantomData<O>,
    _err: PhantomData<E>,
    _workflow: PhantomData<W>,
}

impl<
    P: WorkflowParams,
    S: WorkflowState,
    O: WorkflowOutput,
    E: Into<WorkflowError>,
    W: Workflow<State = S, Error = E>,
> PersistedRunner<P, S, O, E, W>
{
    fn new() -> Self {
        Self {
            _params: PhantomData,
            _state: PhantomData,
            _output: PhantomData,
            _err: PhantomData,
            _workflow: PhantomData,
        }
    }
}

impl<P, S, O, E, W> WorkflowRunner for PersistedRunner<P, S, O, E, W>
where
    P: WorkflowParams,
    S: WorkflowState,
    O: WorkflowOutput,
    E: Into<WorkflowError>,
    W: Workflow<Params = P, State = S, Output = O, Error = E>,
{
    fn step(
        &self,
        params: &PersistedValue,
        state: &PersistedValue,
    ) -> Result<Transition<PersistedValue, PersistedValue>, WorkflowError> {
        // Deserialize state and data
        let params: P = params.load()?;
        let state: S = state.load()?;

        // Instantiate and run:
        let workflow = W::load(params).map_err(|e| e.into())?;
        let result = workflow.step(&state).map_err(|e| e.into())?;

        // Translate outcome:
        match result {
            Transition::None => Ok(Transition::None),
            Transition::Next(s) => Ok(Transition::Next(PersistedValue::store(s)?)),
            Transition::Final(o) => Ok(Transition::Final(PersistedValue::store(o)?)),
        }
    }
}

pub trait Runnable
where
    Self: Workflow + Sized + 'static,
{
    fn runner() -> Box<dyn WorkflowRunner + 'static> {
        Box::new(PersistedRunner::<_, _, _, _, Self>::new())
    }
}
