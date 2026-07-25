use anyhow::anyhow;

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
pub enum DeallocationData {
    AssetFlow(Option<PersistedWorkflow>),
}

impl Default for DeallocationData {
    fn default() -> Self {
        DeallocationData::AssetFlow(Default::default())
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
pub enum DeallocationState {
    Initial,
    WaitingAsset,
    Done,
}

impl Workflow for Deallocation {
    type Params = DeallocationParams;
    type State = DeallocationState;
    type Data = DeallocationData;
    type Output = ();
    type Error = anyhow::Error;

    fn new(params: Self::Params) -> Result<Self, Self::Error> {
        Ok(Self { params })
    }

    fn step(
        &self,
        state: &Self::State,
        data: &Self::Data,
    ) -> Result<Transition<Self::State, Self::Data, Self::Output>, Self::Error> {
        match (state, data) {
            (DeallocationState::Initial, _) => {
                println!("Starting nested flow SolDealloc");
                Ok(Transition::Both(
                    DeallocationState::WaitingAsset,
                    DeallocationData::AssetFlow(Some(PersistedWorkflow::new(
                        SolDeallocParams {
                            amount: self.params.amount.clone(),
                        },
                        SolDeallocState::Initial,
                        SolDeallocData { counter: 4 },
                    )?)),
                ))
            }
            (DeallocationState::WaitingAsset, DeallocationData::AssetFlow(Some(flow))) => {
                let runner = build_runner::<SolDealloc>();
                let transition = flow.step(runner.as_ref())?;
                Ok(match transition {
                    Transition::State(next_state) => Transition::Data(DeallocationData::AssetFlow(
                        Some(flow.clone().with_state(next_state)?),
                    )),
                    Transition::Data(new_data) => Transition::Data(DeallocationData::AssetFlow(
                        Some(flow.clone().with_data(new_data)?),
                    )),
                    Transition::Both(next_state, new_data) => {
                        Transition::Data(DeallocationData::AssetFlow(Some(
                            flow.clone().with_state(next_state)?.with_data(new_data)?,
                        )))
                    }
                    Transition::None => Transition::None,
                    Transition::Final(_) => Transition::State(DeallocationState::Done),
                })
            }
            (DeallocationState::WaitingAsset, DeallocationData::AssetFlow(None)) => {
                Err(anyhow!("Missing asset flow"))
            }
            (DeallocationState::Done, _) => {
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
    Step1,
    Step2,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct SolDeallocData {
    counter: u32,
}

struct SolDealloc {
    _params: SolDeallocParams,
}

impl Workflow for SolDealloc {
    type Params = SolDeallocParams;
    type State = SolDeallocState;
    type Data = SolDeallocData;
    type Output = ();
    type Error = anyhow::Error;

    fn new(params: Self::Params) -> Result<Self, Self::Error> {
        Ok(Self { _params: params })
    }

    fn step(
        &self,
        state: &Self::State,
        data: &Self::Data,
    ) -> Result<Transition<Self::State, Self::Data, Self::Output>, Self::Error> {
        match state {
            SolDeallocState::Initial => {
                println!("SolDealloc initial!");
                Ok(Transition::State(SolDeallocState::Step1))
            }
            SolDeallocState::Step1 => {
                println!("SolDealloc Step 1");
                if data.counter > 0 {
                    Ok(Transition::Data(SolDeallocData {
                        counter: data.counter - 1,
                    }))
                } else {
                    Ok(Transition::State(SolDeallocState::Step2))
                }
            }
            SolDeallocState::Step2 => {
                println!("SolDealloc Step 2");
                Ok(Transition::Final(()))
            }
        }
    }
}
