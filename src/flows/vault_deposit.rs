use crate::workflow::{Transition, Workflow, WorkflowRunner, build_runner};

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

impl Workflow for VaultDeposit {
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
