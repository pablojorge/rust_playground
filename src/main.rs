enum Transition<S> {
    Next(S),
    None,
    Final
}

trait Workflow {
    type State: serde::Serialize;
    type Data: serde::Serialize;
    type Error;

    fn name(&self) -> String;
    fn step(
        &self,
        state: &Self::State,
        data: &mut Self::Data,
    ) -> Result<Transition<Self::State>, Self::Error>;
}

mod vault_deposit {
    use super::{Transition, Workflow};

    pub struct VaultDeposit;

    #[derive(serde::Serialize)]
    pub struct Data {
        pub count: u32,
    }

    #[derive(serde::Serialize)]
    pub enum State {
        Initial,
        ApproveRequested,
        DepositRequested,
    }

    pub enum Error {
        Generic(String),
    }

    impl Workflow for VaultDeposit {
        type State = State;
        type Data = Data;
        type Error = Error;

        fn name(&self) -> String {
            "VaultDeposit".to_string()
        }

        fn step(
            &self,
            state: &Self::State,
            data: &mut Self::Data,
        ) -> Result<Transition<Self::State>, Self::Error> {
            match state {
                State::Initial => {
                    println!("Requesting approve...");
                    Ok(Transition::Next(State::ApproveRequested))
                }
                State::ApproveRequested => {
                    if data.count > 0_u32 {
                        println!("Not executed yet ({}), waiting...", data.count);
                        data.count -= 1;
                        Ok(Transition::None)
                    } else {
                        println!("Approve executed, requesting deposit");
                        Ok(Transition::Next(State::DepositRequested))
                    }
                }
                State::DepositRequested => {
                    println!("Deposit confirmed, leaving...");
                    Ok(Transition::Final)
                }
            }
        }
    }
}

fn run_workflow<S: serde::Serialize, D: serde::Serialize, E>(
    workflow: impl Workflow<State = S, Data = D, Error = E>,
    starting_state: S,
    initial_data: D
) -> Result<(), E> {
    let mut state = starting_state;
    let mut data = initial_data;

    println!("Running workflow '{}'...", workflow.name());

    loop {
        let state_dump = serde_json::to_string(&state).unwrap();
        println!("[.] Current state: {state_dump}, processing...");
        match workflow.step(&state, &mut data) {
            Ok(Transition::Next(next)) => {
                let next_dump = serde_json::to_string(&next).unwrap();
                println!("[+] Transition from {state_dump} to {next_dump}");
                state = next;
            }
            Ok(Transition::None) => {
                println!("[-] State remains at {state_dump}")
            }
            Ok(Transition::Final) => {
                println!("[-] Reached final state, leaving...");
                break;
            }
            Err(e) => {
                println!("[!] Error processing {state_dump}")
            }
        }
    }

    Ok(())
}

fn main() {
    let flow = vault_deposit::VaultDeposit;

    match run_workflow(flow, vault_deposit::State::Initial, vault_deposit::Data { count: 3 }) {
        Ok(_) => println!("Success"),
        Err(_) => println!("Error"),
    }
}
