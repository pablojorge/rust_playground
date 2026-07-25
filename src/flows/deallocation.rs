use crate::workflow::{
    Transition, Workflow, WorkflowRunner, build_runner, registry::PersistedWorkflow,
};

struct Deallocation {
    params: DeallocationParams,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct DeallocationParams {
    pub asset: String,
    pub amount: String,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub enum DeallocationState {
    Initial,
    WaitingAsset(PersistedWorkflow),
    Done,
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
                    PersistedWorkflow::new(
                        SolDeallocParams {
                            amount: self.params.amount.clone(),
                        },
                        SolDeallocState::Initial,
                    )?,
                )))
            }
            DeallocationState::WaitingAsset(flow) => {
                let runner = build_runner::<SolDealloc>();
                let transition = flow.step(runner.as_ref())?;
                Ok(match transition {
                    Transition::Next(next_state) => Transition::Next(
                        DeallocationState::WaitingAsset(flow.clone().with_state(next_state)?),
                    ),
                    Transition::None => Transition::None,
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
