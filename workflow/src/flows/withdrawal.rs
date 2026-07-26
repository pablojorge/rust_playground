use crate::workflow::{
    PersistedWorkflow, Runnable, Transition, Workflow, WorkflowError, persistence::Initializable,
    registry::Registrable,
};

pub struct Withdrawal {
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

    fn load(params: Self::Params) -> Result<Self, Self::Error> {
        Ok(Self { params })
    }

    fn step(
        &self,
        state: &Self::State,
    ) -> Result<Transition<Self::State, Self::Output>, Self::Error> {
        match state {
            State::Initial => {
                println!(
                    "Withdrawal: Requesting approval of {} {}...",
                    self.params.amount, self.params.asset
                );

                Ok(Transition::Next(State::WaitingApproval(5)))
            }
            State::WaitingApproval(counter) => {
                println!("Withdrawal: Waiting Approval ({counter})");
                if *counter > 0 {
                    Ok(Transition::Next(State::WaitingApproval(counter - 1)))
                } else {
                    println!(
                        "Withdrawal: Approving request of {} {}...",
                        self.params.amount, self.params.asset
                    );
                    Ok(Transition::Next(State::NotBroadcasted(
                        "raw_tx".to_string(),
                    )))
                }
            }
            State::NotBroadcasted(raw_tx) => {
                println!("Withdrawal: Broadcasting tx '{raw_tx}'...");
                Ok(Transition::Next(State::WaitingConfirmation(5)))
            }
            State::WaitingConfirmation(counter) => {
                println!("Withdrawal: WaitingConfirmation({counter})");
                if *counter > 0 {
                    Ok(Transition::Next(State::WaitingConfirmation(counter - 1)))
                } else {
                    println!("Withdrawal: Confirmed, leaving...");
                    Ok(Transition::Final(()))
                }
            }
        }
    }
}

impl Initializable for Withdrawal {
    type Params = Params;

    fn init(params: Self::Params) -> Result<PersistedWorkflow, WorkflowError> {
        PersistedWorkflow::new(params, State::Initial)
    }
}

impl Runnable for Withdrawal {}

impl Registrable for Withdrawal {
    fn get_key() -> String {
        "Withdrawal".to_string()
    }
}
