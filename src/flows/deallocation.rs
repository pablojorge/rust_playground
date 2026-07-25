use crate::workflow::{
    Transition, Workflow, WorkflowError, WorkflowRunner, build_runner, registry::PersistedWorkflow,
};

struct Deallocation {
    params: DeallocationParams,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct DeallocationParams {
    pub asset: Asset,
    pub amount: String,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub enum DeallocationState {
    Initial,
    WaitingAsset(Asset, PersistedWorkflow),
    Done,
}

#[derive(serde::Serialize, serde::Deserialize, Clone)]
pub enum Asset {
    Solana,
}

impl Asset {
    fn runner(&self) -> Box<dyn WorkflowRunner> {
        match self {
            Asset::Solana => build_runner::<SolDealloc>(),
        }
    }

    fn init_flow(&self, amount: String) -> Result<PersistedWorkflow, WorkflowError> {
        match self {
            Asset::Solana => SolDealloc::init_flow(amount),
        }
    }
}

impl Workflow for Deallocation {
    type Params = DeallocationParams;
    type State = DeallocationState;
    type Output = ();
    type Error = anyhow::Error;

    fn new(params: Self::Params) -> Result<Self, Self::Error> {
        Ok(Self { params })
    }

    fn step(
        &self,
        state: &Self::State,
    ) -> Result<Transition<Self::State, Self::Output>, Self::Error> {
        match state {
            DeallocationState::Initial => {
                println!("Starting nested flow SolDealloc");
                Ok(Transition::Next(DeallocationState::WaitingAsset(
                    self.params.asset.clone(),
                    self.params.asset.init_flow(self.params.amount.clone())?,
                )))
            }
            DeallocationState::WaitingAsset(asset, flow) => {
                println!("Waiting for child asset...");
                let runner = asset.runner();
                let transition = flow.step(runner.as_ref())?;
                Ok(match transition {
                    Transition::None => Transition::None,
                    Transition::Next(next_state) => {
                        Transition::Next(DeallocationState::WaitingAsset(
                            asset.clone(),
                            flow.clone().with_state(next_state)?,
                        ))
                    }
                    Transition::Final(_) => Transition::Next(DeallocationState::Done),
                })
            }
            DeallocationState::Done => {
                println!("Asset flow finished!");
                Ok(Transition::Final(()))
            }
        }
    }
}

pub fn get_runner() -> Box<dyn WorkflowRunner> {
    build_runner::<Deallocation>()
}

#[derive(serde::Serialize, serde::Deserialize)]
struct SolDeallocParams {
    amount: String,
}

#[derive(serde::Serialize, serde::Deserialize)]
enum SolDeallocState {
    Initial,
    Step1(u32),
    Step2,
}

struct SolDealloc {
    _params: SolDeallocParams,
}

impl SolDealloc {
    fn init_flow(amount: String) -> Result<PersistedWorkflow, WorkflowError> {
        Ok(PersistedWorkflow::new(
            SolDeallocParams { amount },
            SolDeallocState::Initial,
        )?)
    }
}

impl Workflow for SolDealloc {
    type Params = SolDeallocParams;
    type State = SolDeallocState;
    type Output = ();
    type Error = anyhow::Error;

    fn new(params: Self::Params) -> Result<Self, Self::Error> {
        Ok(Self { _params: params })
    }

    fn step(
        &self,
        state: &Self::State,
    ) -> Result<Transition<Self::State, Self::Output>, Self::Error> {
        match state {
            SolDeallocState::Initial => {
                println!("SolDealloc initial!");
                Ok(Transition::Next(SolDeallocState::Step1(5)))
            }
            SolDeallocState::Step1(counter) => {
                println!("SolDealloc Step 1");
                if *counter > 0 {
                    Ok(Transition::Next(SolDeallocState::Step1(counter - 1)))
                } else {
                    Ok(Transition::Next(SolDeallocState::Step2))
                }
            }
            SolDeallocState::Step2 => {
                println!("SolDealloc Step 2");
                Ok(Transition::Final(()))
            }
        }
    }
}
