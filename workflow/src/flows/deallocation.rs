use crate::workflow::{
    PersistedWorkflow, Runnable, Transition, Workflow, WorkflowError, WorkflowRunner,
    nested::{NestedTransition, NestedWorkflow},
    persistence::Initializable,
    registry::Registrable,
};

pub struct Deallocation {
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
    WaitingAsset(Asset, NestedWorkflow),
    Done,
}

#[derive(serde::Serialize, serde::Deserialize, Clone)]
pub enum Asset {
    Solana,
}

impl Asset {
    fn runner(&self) -> Box<dyn WorkflowRunner> {
        match self {
            Asset::Solana => SolDealloc::runner(),
        }
    }

    fn new_flow(&self, amount: String) -> Result<NestedWorkflow, WorkflowError> {
        match self {
            Asset::Solana => SolDealloc::new_flow(amount),
        }
    }
}

impl Workflow for Deallocation {
    type Params = DeallocationParams;
    type State = DeallocationState;
    type Output = ();
    type Error = anyhow::Error;

    fn load(params: Self::Params) -> Result<Self, Self::Error> {
        Ok(Self { params })
    }

    fn step(
        &self,
        state: &Self::State,
    ) -> Result<Transition<Self::State, Self::Output>, Self::Error> {
        match state {
            DeallocationState::Initial => {
                println!("Deallocation: Starting nested flow SolDealloc");
                Ok(Transition::Next(DeallocationState::WaitingAsset(
                    self.params.asset.clone(),
                    self.params.asset.new_flow(self.params.amount.clone())?,
                )))
            }
            DeallocationState::WaitingAsset(asset, nested) => {
                println!("Deallocation: Waiting for child asset...");
                let runner = asset.runner();
                let transition = nested.step(runner.as_ref())?;
                Ok(match transition {
                    NestedTransition::None => Transition::None,
                    NestedTransition::Pending(next_nested) => Transition::Next(
                        DeallocationState::WaitingAsset(asset.clone(), next_nested),
                    ),
                    NestedTransition::Done(()) => Transition::Next(DeallocationState::Done),
                })
            }
            DeallocationState::Done => {
                println!("Deallocation: Asset flow finished!");
                Ok(Transition::Final(()))
            }
        }
    }
}

impl Initializable for Deallocation {
    type Params = DeallocationParams;

    fn init(params: Self::Params) -> Result<PersistedWorkflow, WorkflowError> {
        PersistedWorkflow::new(params, DeallocationState::Initial)
    }
}

impl Runnable for Deallocation {}

impl Registrable for Deallocation {
    fn get_key() -> String {
        "Deallocation".to_string()
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
struct SolDeallocParams {
    amount: String,
}

#[derive(serde::Serialize, serde::Deserialize)]
enum SolDeallocState {
    Initial,
    WaitingSplit(NestedWorkflow),
    Step2(String),
}

struct SolDealloc {
    params: SolDeallocParams,
}

impl SolDealloc {
    fn new_flow(amount: String) -> Result<NestedWorkflow, WorkflowError> {
        Ok(NestedWorkflow::new(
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

    fn load(params: Self::Params) -> Result<Self, Self::Error> {
        Ok(Self { params })
    }

    fn step(
        &self,
        state: &Self::State,
    ) -> Result<Transition<Self::State, Self::Output>, Self::Error> {
        match state {
            SolDeallocState::Initial => {
                println!("SolDealloc: Switching to WaitingSplit");
                Ok(Transition::Next(SolDeallocState::WaitingSplit(
                    Split::new_flow(self.params.amount.clone())?,
                )))
            }
            SolDeallocState::WaitingSplit(split) => {
                println!("SolDealloc: Waiting split...");
                let runner = Split::runner();
                let transition = split.step(runner.as_ref())?;
                Ok(match transition {
                    NestedTransition::None => Transition::None,
                    NestedTransition::Pending(nested) => {
                        Transition::Next(SolDeallocState::WaitingSplit(nested))
                    }
                    NestedTransition::Done(output) => {
                        Transition::Next(SolDeallocState::Step2(output))
                    }
                })
            }
            SolDeallocState::Step2(tx) => {
                println!("SolDealloc: Step 2, obtained {tx} from prev step");
                Ok(Transition::Final(()))
            }
        }
    }
}

impl Runnable for SolDealloc {}

#[derive(serde::Serialize, serde::Deserialize)]
struct SplitParams {
    amount: String,
}

#[derive(serde::Serialize, serde::Deserialize)]
enum SplitState {
    Initial,
    SplitRequested,
}

struct Split {
    params: SplitParams,
}

impl Split {
    fn new_flow(amount: String) -> Result<NestedWorkflow, WorkflowError> {
        Ok(NestedWorkflow::new(
            SplitParams { amount },
            SplitState::Initial,
        )?)
    }
}

impl Workflow for Split {
    type Params = SplitParams;
    type State = SplitState;
    type Output = String;
    type Error = anyhow::Error;

    fn load(params: Self::Params) -> Result<Self, Self::Error> {
        Ok(Self { params })
    }

    fn step(
        &self,
        state: &Self::State,
    ) -> Result<Transition<Self::State, Self::Output>, Self::Error> {
        match state {
            SplitState::Initial => {
                println!("Split: Requesting split of {}", self.params.amount);
                Ok(Transition::Next(SplitState::SplitRequested))
            }
            SplitState::SplitRequested => {
                let split_tx = "0xfake_split_tx";
                println!("Split: Split confirmed on tx {split_tx}");
                Ok(Transition::Final(split_tx.to_string()))
            }
        }
    }
}

impl Runnable for Split {}
