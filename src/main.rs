use std::{collections::HashMap, fmt::Display, marker::PhantomData};

use serde::{Deserialize, Serialize};

enum Transition<S, D> {
    State(S),
    Data(D),
    Both(S, D),
    None,
    Final,
}

#[derive(Debug)]
struct WorkflowError(String);

impl ToString for WorkflowError {
    fn to_string(&self) -> String {
        self.0.clone()
    }
}

trait WorkflowState: serde::Serialize + serde::de::DeserializeOwned {}
impl<T> WorkflowState for T where T: serde::Serialize + serde::de::DeserializeOwned {}

trait WorkflowData: serde::Serialize + serde::de::DeserializeOwned {}
impl<T> WorkflowData for T where T: serde::Serialize + serde::de::DeserializeOwned {}

#[derive(Clone, Default, Serialize, Deserialize)]
struct PersistedState(serde_json::Value);

impl PersistedState {
    fn serialize<S: WorkflowState>(state: S) -> Result<Self, WorkflowError> {
        Ok(Self(
            serde_json::to_value(state).map_err(|e| WorkflowError(e.to_string()))?,
        ))
    }

    fn deserialize<S: WorkflowState>(&self) -> Result<S, WorkflowError> {
        serde_json::from_value(self.0.clone()).map_err(|e| WorkflowError(e.to_string()))
    }
}

impl Display for PersistedState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

#[derive(Clone, Default, Serialize, Deserialize)]
struct PersistedData(serde_json::Value);

impl PersistedData {
    fn serialize<S: WorkflowData>(data: S) -> Result<Self, WorkflowError> {
        Ok(Self(
            serde_json::to_value(data).map_err(|e| WorkflowError(e.to_string()))?,
        ))
    }

    fn deserialize<S: WorkflowData>(&self) -> Result<S, WorkflowError> {
        serde_json::from_value(self.0.clone()).map_err(|e| WorkflowError(e.to_string()))
    }
}

impl Display for PersistedData {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

trait Workflow {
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

trait WorkflowRunner {
    #[must_use]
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
        let state: S = state.deserialize()?;
        let data: D = data.deserialize()?;

        // Instantiate and run:
        let workflow = W::new();
        let result = workflow.step(&state, &data).map_err(|e| e.into())?;

        // Translate outcome:
        match result {
            Transition::State(s) => Ok(Transition::State(PersistedState::serialize(s)?)),
            Transition::Data(d) => Ok(Transition::Data(PersistedData::serialize(d)?)),
            Transition::Both(s, d) => Ok(Transition::Both(
                PersistedState::serialize(s)?,
                PersistedData::serialize(d)?,
            )),
            Transition::None => Ok(Transition::None),
            Transition::Final => Ok(Transition::Final),
        }
    }
}

fn build_runner<'a, W: Workflow + 'a>() -> Box<dyn WorkflowRunner + 'a> {
    Box::new(GenericRunner::<_, _, _, W>::new())
}

mod vault_deposit {
    use super::{Transition, Workflow, WorkflowError, WorkflowRunner};
    use crate::build_runner;

    struct VaultDeposit;

    #[derive(serde::Serialize, serde::Deserialize)]
    pub struct Data {
        pub count: u32,
    }

    #[derive(serde::Serialize, serde::Deserialize)]
    pub enum State {
        Initial,
        ApproveRequested,
        DepositRequested,
    }

    pub enum Error {
        Generic(String),
    }

    impl Into<WorkflowError> for Error {
        fn into(self) -> WorkflowError {
            match self {
                Error::Generic(s) => WorkflowError(s),
            }
        }
    }

    impl Workflow for VaultDeposit {
        type State = State;
        type Data = Data;
        type Error = Error;

        fn new() -> Self {
            Self
        }

        fn step(
            &self,
            state: &Self::State,
            data: &Self::Data,
        ) -> Result<Transition<Self::State, Self::Data>, Self::Error> {
            match state {
                State::Initial => {
                    self.request_approve();
                    Ok(Transition::State(State::ApproveRequested))
                }
                State::ApproveRequested => {
                    if data.count > 0_u32 {
                        println!("Not executed yet ({}), waiting...", data.count);
                        Ok(Transition::Data(Data {
                            count: data.count - 1,
                        }))
                    } else {
                        self.request_deposit();
                        Ok(Transition::State(State::DepositRequested))
                    }
                }
                State::DepositRequested => {
                    println!("Deposit confirmed, leaving...");
                    Ok(Transition::Final)
                }
            }
        }
    }

    impl VaultDeposit {
        fn request_approve(&self) {
            println!("Requesting approve...");
        }

        fn request_deposit(&self) {
            println!("Requesting deposit...");
        }
    }

    pub fn get_runner() -> Box<dyn WorkflowRunner> {
        build_runner::<VaultDeposit>()
    }
}

#[derive(serde::Serialize, serde::Deserialize, Default)]
struct NestedFlow {
    pub state: PersistedState,
    pub data: PersistedData,
}

enum NestedTransition {
    Next(NestedFlow),
    None,
    Final,
}

impl NestedFlow {
    fn new<S: WorkflowState, D: WorkflowData>(state: S, data: D) -> Result<Self, WorkflowError> {
        Ok(Self {
            state: PersistedState::serialize(state)?,
            data: PersistedData::serialize(data)?,
        })
    }

    fn step(&self, runner: &dyn WorkflowRunner) -> Result<NestedTransition, WorkflowError> {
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

impl<S, D> From<NestedTransition> for Transition<S, D>
where
    S: WorkflowState,
    D: WorkflowData + From<NestedFlow>,
{
    fn from(value: NestedTransition) -> Self {
        match value {
            NestedTransition::Next(nested) => Transition::Data(D::from(nested)),
            NestedTransition::None => Transition::None,
            NestedTransition::Final => Transition::Final,
        }
    }
}

mod nested_flows {
    use super::{NestedFlow, Transition, Workflow, WorkflowError, WorkflowRunner, build_runner};

    struct ParentFlow;

    #[derive(serde::Serialize, serde::Deserialize)]
    pub enum ParentData {
        ChildFlow(NestedFlow),
    }

    impl Default for ParentData {
        fn default() -> Self {
            ParentData::ChildFlow(Default::default())
        }
    }

    impl From<NestedFlow> for ParentData {
        fn from(value: NestedFlow) -> Self {
            ParentData::ChildFlow(value)
        }
    }

    #[derive(serde::Serialize, serde::Deserialize)]
    pub enum ParentState {
        Initial,
        WaitingChild,
    }

    pub enum Error {
        Generic(String),
    }

    impl Into<WorkflowError> for Error {
        fn into(self) -> WorkflowError {
            match self {
                Error::Generic(s) => WorkflowError(s),
            }
        }
    }

    impl From<WorkflowError> for Error {
        fn from(value: WorkflowError) -> Self {
            Self::Generic(value.to_string())
        }
    }

    impl Workflow for ParentFlow {
        type State = ParentState;
        type Data = ParentData;
        type Error = Error;

        fn new() -> Self {
            Self
        }

        fn step(
            &self,
            state: &Self::State,
            data: &Self::Data,
        ) -> Result<Transition<Self::State, Self::Data>, Self::Error> {
            match (state, data) {
                (ParentState::Initial, _) => {
                    println!("Starting nested flow FlavorA");
                    Ok(Transition::Both(
                        ParentState::WaitingChild,
                        ParentData::ChildFlow(NestedFlow::new(
                            FlavorAState::Initial,
                            FlavorAData { counter: 4 },
                        )?),
                    ))
                }
                (ParentState::WaitingChild, ParentData::ChildFlow(flow)) => {
                    let runner = build_runner::<FlavorA>();
                    Ok(flow.step(runner.as_ref())?.into())
                }
            }
        }
    }

    pub fn get_runner() -> Box<dyn WorkflowRunner> {
        build_runner::<ParentFlow>()
    }

    #[derive(serde::Serialize, serde::Deserialize)]
    enum FlavorAState {
        Initial,
        Step1,
        Step2,
    }

    #[derive(serde::Serialize, serde::Deserialize)]
    struct FlavorAData {
        counter: u32,
    }

    struct FlavorA;

    impl Workflow for FlavorA {
        type State = FlavorAState;
        type Data = FlavorAData;
        type Error = Error;

        fn new() -> Self {
            Self
        }

        fn step(
            &self,
            state: &Self::State,
            data: &Self::Data,
        ) -> Result<Transition<Self::State, Self::Data>, Self::Error> {
            match state {
                FlavorAState::Initial => {
                    println!("FlavorA initial!");
                    Ok(Transition::State(FlavorAState::Step1))
                }
                FlavorAState::Step1 => {
                    println!("FlavorA Step 1");
                    if data.counter > 0 {
                        Ok(Transition::Data(FlavorAData {
                            counter: data.counter - 1,
                        }))
                    } else {
                        Ok(Transition::State(FlavorAState::Step2))
                    }
                }
                FlavorAState::Step2 => {
                    println!("FlavorA Step 2");
                    Ok(Transition::Final)
                }
            }
        }
    }
}

struct RunnerRegistry {
    registry: HashMap<String, Box<dyn WorkflowRunner>>,
}

impl RunnerRegistry {
    fn new() -> Self {
        Self {
            registry: Default::default(),
        }
    }

    fn register(&mut self, flow: &str, runner: Box<dyn WorkflowRunner>) {
        self.registry.insert(flow.to_string(), runner);
    }
}

struct PersistedWorkflow {
    id: u32,
    flow: String,
    state: PersistedState,
    data: PersistedData,
    finished: bool,
}

impl PersistedWorkflow {
    fn new<S: WorkflowState, D: WorkflowData>(
        flow: String,
        state: S,
        data: D,
    ) -> Result<Self, WorkflowError> {
        Ok(Self {
            id: 0,
            flow,
            state: PersistedState::serialize(state)?,
            data: PersistedData::serialize(data)?,
            finished: false,
        })
    }
}

struct WorkflowsProcessor {
    registry: RunnerRegistry,
    store: HashMap<u32, PersistedWorkflow>,
}

impl WorkflowsProcessor {
    fn new(registry: RunnerRegistry) -> Self {
        Self {
            registry,
            store: Default::default(),
        }
    }

    fn add(&mut self, flow: PersistedWorkflow) {
        self.store.insert(flow.id, flow);
    }

    // Return true if there's at least one pending item
    fn process(&mut self) -> bool {
        let mut some_pending = false;
        for (id, flow) in self.store.iter_mut() {
            if flow.finished {
                println!("Flow {id} is finished, skipping");
                continue;
            }

            println!("\nFlow {id} is NOT finished, processing");
            let Some(runner) = self.registry.registry.get(&flow.flow) else {
                panic!("No runner registered for {}", flow.flow);
            };
            println!(
                "[.] Current state: {}, current data: {}, processing...",
                flow.state, flow.data
            );
            match runner.step(&flow.state, &flow.data) {
                Ok(Transition::State(next)) => {
                    println!("[+] Transition from state {} to {}", flow.state, next);
                    flow.state = next;
                }
                Ok(Transition::Data(new_data)) => {
                    println!("[+] Data updated from {} to {}", flow.data, new_data);
                    flow.data = new_data;
                }
                Ok(Transition::Both(next, new_data)) => {
                    println!(
                        "[+] State '{}' -> '{}', data: '{}' -> '{}'",
                        flow.state, next, flow.data, new_data
                    );
                    flow.state = next;
                    flow.data = new_data;
                }
                Ok(Transition::None) => {
                    println!("[-] State and data remain unchanged")
                }
                Ok(Transition::Final) => {
                    println!("[-] Reached final state, leaving...");
                    flow.finished = true;
                    continue;
                }
                Err(e) => {
                    println!("[!] Error processing {}", e.0)
                }
            }
            some_pending = true;
        }
        some_pending
    }
}

fn main() {
    let mut runners = RunnerRegistry::new();
    runners.register("vault_deposit", vault_deposit::get_runner());
    runners.register("parent_flow", nested_flows::get_runner());

    let mut store = WorkflowsProcessor::new(runners);
    store.add(
        PersistedWorkflow::new(
            "vault_deposit".to_string(),
            vault_deposit::State::Initial,
            vault_deposit::Data { count: 3 },
        )
        .unwrap(),
    );
    store.add(
        PersistedWorkflow::new(
            "parent_flow".to_string(),
            nested_flows::ParentState::Initial,
            nested_flows::ParentData::default(),
        )
        .unwrap(),
    );

    loop {
        if !store.process() {
            println!("All processed!");
            break;
        }
    }
}
