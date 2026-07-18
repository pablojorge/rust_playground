use std::{collections::HashMap, marker::PhantomData};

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
    fn step(&self, state: &str, data: &str) -> Result<Transition<String, String>, WorkflowError>;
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
    fn step(&self, state: &str, data: &str) -> Result<Transition<String, String>, WorkflowError> {
        // Deserialize state and data
        let state: S = serde_json::from_str(state).map_err(|e| WorkflowError(e.to_string()))?;
        let data: D = serde_json::from_str(data).map_err(|e| WorkflowError(e.to_string()))?;

        // Instantiate and run:
        let workflow = W::new();
        let result = workflow.step(&state, &data).map_err(|e| e.into())?;

        // Translate outcome:
        match result {
            Transition::State(s) => Ok(Transition::State(
                serde_json::to_string(&s).map_err(|e| WorkflowError(e.to_string()))?,
            )),
            Transition::Data(d) => Ok(Transition::Data(
                serde_json::to_string(&d).map_err(|e| WorkflowError(e.to_string()))?,
            )),
            Transition::Both(s, d) => Ok(Transition::Both(
                serde_json::to_string(&s).map_err(|e| WorkflowError(e.to_string()))?,
                serde_json::to_string(&d).map_err(|e| WorkflowError(e.to_string()))?,
            )),
            Transition::None => Ok(Transition::None),
            Transition::Final => Ok(Transition::Final),
        }
    }
}

trait Runnable {
    fn get_runner(&self) -> Box<dyn WorkflowRunner>;
}

mod vault_deposit {
    use super::{GenericRunner, Transition, Workflow, WorkflowError, WorkflowRunner};

    pub struct VaultDeposit;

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
        Box::new(GenericRunner::<_, _, _, VaultDeposit>::new())
    }
}

#[derive(serde::Serialize, serde::Deserialize, Default)]
struct NestedFlow {
    pub flow: String,
    pub state: String,
    pub data: String,
}

enum NestedTransition {
    Next(NestedFlow),
    None,
    Final,
}

impl NestedFlow {
    fn new<T: serde::Serialize, S: WorkflowState, D: WorkflowData>(
        flow: T,
        state: S,
        data: D,
    ) -> Self {
        Self {
            flow: serde_json::to_string(&flow).unwrap(),
            state: serde_json::to_string(&state).unwrap(),
            data: serde_json::to_string(&data).unwrap(),
        }
    }

    fn flow<T: serde::de::DeserializeOwned + Runnable>(&self) -> Result<T, WorkflowError> {
        Ok(serde_json::from_str(&self.flow).unwrap())
    }

    fn step<T: serde::de::DeserializeOwned + Runnable>(
        &self,
    ) -> Result<NestedTransition, WorkflowError> {
        let flow: T = self.flow()?;
        let runner = flow.get_runner();
        match runner.step(&self.state, &self.data) {
            Err(e) => Err(e),
            Ok(transition) => Ok(match transition {
                Transition::State(state) => NestedTransition::Next(NestedFlow {
                    flow: self.flow.clone(),
                    state: state,
                    data: self.data.clone(),
                }),
                Transition::Data(data) => NestedTransition::Next(NestedFlow {
                    flow: self.flow.clone(),
                    state: self.state.clone(),
                    data: data,
                }),
                Transition::Both(state, data) => NestedTransition::Next(NestedFlow {
                    flow: self.flow.clone(),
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
    use crate::Runnable;

    use super::{GenericRunner, NestedFlow, Transition, Workflow, WorkflowError, WorkflowRunner};

    pub struct ParentFlow;

    #[derive(serde::Serialize, serde::Deserialize, Default)]
    pub struct ParentData {
        pub child: Option<NestedFlow>,
    }

    impl From<NestedFlow> for ParentData {
        fn from(value: NestedFlow) -> Self {
            Self { child: Some(value) }
        }
    }

    #[derive(Clone, serde::Serialize, serde::Deserialize)]
    pub enum ChildFlow {
        FlavorA,
        FlavorB,
    }

    impl Runnable for ChildFlow {
        fn get_runner(&self) -> Box<dyn WorkflowRunner> {
            match self {
                ChildFlow::FlavorA => Box::new(GenericRunner::<_, _, _, FlavorA>::new()),
                ChildFlow::FlavorB => todo!(),
            }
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
            match state {
                ParentState::Initial => {
                    println!("Starting nested flow FlavorA");
                    Ok(Transition::Both(
                        ParentState::WaitingChild,
                        ParentData {
                            child: Some(NestedFlow::new(
                                ChildFlow::FlavorA,
                                FlavorAState::Initial,
                                FlavorAData { counter: 4 },
                            )),
                        },
                    ))
                }
                ParentState::WaitingChild => {
                    let nested = data.child.as_ref().unwrap();
                    let result = nested.step::<ChildFlow>()?;
                    Ok(result.into())
                }
            }
        }
    }

    pub fn get_runner() -> Box<dyn WorkflowRunner> {
        Box::new(GenericRunner::<_, _, _, ParentFlow>::new())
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
    state: String,
    data: String,
    finished: bool,
}

impl PersistedWorkflow {
    fn new(id: u32, flow: String, state: String, data: String) -> Self {
        Self {
            id,
            flow,
            state,
            data,
            finished: false,
        }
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
    store.add(PersistedWorkflow {
        id: 1,
        flow: "vault_deposit".to_string(),
        state: serde_json::to_string(&vault_deposit::State::Initial).unwrap(),
        data: serde_json::to_string(&vault_deposit::Data { count: 3 }).unwrap(),
        finished: false,
    });
    store.add(PersistedWorkflow {
        id: 2,
        flow: "parent_flow".to_string(),
        state: serde_json::to_string(&nested_flows::ParentState::Initial).unwrap(),
        data: serde_json::to_string(&nested_flows::ParentData::default()).unwrap(),
        finished: false,
    });

    loop {
        if !store.process() {
            println!("All processed!");
            break;
        }
    }
}
