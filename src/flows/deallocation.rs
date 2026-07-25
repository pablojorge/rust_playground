use crate::workflow::{
    Transition, Workflow, WorkflowRunner, build_runner,
    nested::{NestedFlow, NestedTransition},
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
    AssetFlow(NestedFlow),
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
                    DeallocationData::AssetFlow(NestedFlow::new(
                        SolDeallocParams {
                            amount: self.params.amount.clone(),
                        },
                        SolDeallocState::Initial,
                        SolDeallocData { counter: 4 },
                    )?),
                ))
            }
            (DeallocationState::WaitingAsset, DeallocationData::AssetFlow(flow)) => {
                let runner = build_runner::<SolDealloc>();
                Ok(match flow.step(runner.as_ref())? {
                    NestedTransition::Next(nested_flow) => {
                        Transition::Data(DeallocationData::AssetFlow(nested_flow))
                    }
                    NestedTransition::None => Transition::None,
                    NestedTransition::Final(()) => Transition::State(DeallocationState::Done),
                })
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
