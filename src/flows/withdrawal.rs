use crate::workflow::{Transition, Workflow, WorkflowRunner, build_runner};

struct Withdrawal {
    params: Params,
}

#[derive(serde::Serialize, serde::Deserialize, Clone)]
pub struct Params {
    pub asset: String,
    pub amount: String,
}

#[derive(serde::Serialize, serde::Deserialize, Clone)]
pub struct Data {
    pub counter: u32,
    pub raw_tx: Option<String>,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub enum State {
    Initial,
    WaitingApproval,
    NotBroadcasted,
    WaitingConfirmation,
}

impl Workflow for Withdrawal {
    type Params = Params;
    type State = State;
    type Output = ();
    type Data = Data;
    type Error = anyhow::Error;

    fn new(params: Self::Params) -> Result<Self, Self::Error> {
        Ok(Self { params })
    }

    fn step(
        &self,
        state: &Self::State,
        data: &Self::Data,
    ) -> Result<Transition<Self::State, Self::Data, Self::Output>, Self::Error> {
        match state {
            State::Initial => {
                self.request_approval();
                Ok(Transition::Both(
                    State::WaitingApproval,
                    Data {
                        counter: 5,
                        ..data.clone()
                    },
                ))
            }
            State::WaitingApproval => {
                if data.counter > 0 {
                    Ok(Transition::Data(Data {
                        counter: data.counter - 1,
                        ..data.clone()
                    }))
                } else {
                    self.approve_request();
                    Ok(Transition::Both(
                        State::NotBroadcasted,
                        Data {
                            raw_tx: Some("raw_tx".to_string()),
                            ..data.clone()
                        },
                    ))
                }
            }
            State::NotBroadcasted => {
                println!("Broadcasting tx...");
                Ok(Transition::Both(
                    State::WaitingConfirmation,
                    Data {
                        counter: 5,
                        ..data.clone()
                    },
                ))
            }
            State::WaitingConfirmation => {
                if data.counter > 0 {
                    Ok(Transition::Data(Data {
                        counter: data.counter - 1,
                        ..data.clone()
                    }))
                } else {
                    println!("Withdrawal confirmed, leaving...");
                    Ok(Transition::Final(()))
                }
            }
        }
    }
}

impl Withdrawal {
    fn request_approval(&self) {
        println!(
            "Requesting approval of {} {}...",
            self.params.amount, self.params.asset
        );
    }

    fn approve_request(&self) {
        println!(
            "Approving request of {} {}...",
            self.params.amount, self.params.asset
        );
    }
}

pub fn get_runner() -> Box<dyn WorkflowRunner> {
    build_runner::<Withdrawal>()
}
