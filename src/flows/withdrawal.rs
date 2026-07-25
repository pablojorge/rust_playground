use crate::workflow::{Transition, Workflow, WorkflowRunner, build_runner};

struct Withdrawal {
    params: Params,
}

#[derive(serde::Serialize, serde::Deserialize, Clone)]
pub struct Params {
    pub asset: String,
    pub amount: String,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub enum State {
    Initial,
    WaitingApproval(u32),
    NotBroadcasted(String),
    WaitingConfirmation(u32),
}

impl Workflow for Withdrawal {
    type Params = Params;
    type State = State;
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
            State::Initial => {
                self.request_approval();
                Ok(Transition::Next(State::WaitingApproval(5)))
            }
            State::WaitingApproval(counter) => {
                if *counter > 0 {
                    Ok(Transition::Next(State::WaitingApproval(counter - 1)))
                } else {
                    self.approve_request();
                    Ok(Transition::Next(State::NotBroadcasted(
                        "raw_tx".to_string(),
                    )))
                }
            }
            State::NotBroadcasted(raw_tx) => {
                println!("Broadcasting tx '{raw_tx}'...");
                Ok(Transition::Next(State::WaitingConfirmation(5)))
            }
            State::WaitingConfirmation(counter) => {
                if *counter > 0 {
                    Ok(Transition::Next(State::WaitingConfirmation(counter - 1)))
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
