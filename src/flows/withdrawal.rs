use crate::workflow::{Transition, Workflow, WorkflowRunner, build_runner};

struct Withdrawal;

#[derive(serde::Serialize, serde::Deserialize, Clone)]
pub struct Data {
    pub asset: String,
    pub amount: String,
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
    type State = State;
    type Data = Data;
    type Error = anyhow::Error;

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
                self.request_approval(data);
                Ok(Transition::State(State::WaitingApproval))
            }
            State::WaitingApproval => {
                self.approve_request(data);
                Ok(Transition::Both(
                    State::NotBroadcasted,
                    Data {
                        raw_tx: Some("raw_tx".to_string()),
                        ..data.clone()
                    },
                ))
            }
            State::NotBroadcasted => {
                println!("Broadcasting tx...");
                Ok(Transition::State(State::WaitingConfirmation))
            }
            State::WaitingConfirmation => {
                println!("Withdrawal confirmed, leaving...");
                Ok(Transition::Final)
            }
        }
    }
}

impl Withdrawal {
    fn request_approval(&self, data: &Data) {
        println!("Requesting approval of {} {}...", data.amount, data.asset);
    }

    fn approve_request(&self, data: &Data) {
        println!("Approving request of {} {}...", data.amount, data.asset);
    }
}

pub fn get_runner() -> Box<dyn WorkflowRunner> {
    build_runner::<Withdrawal>()
}
