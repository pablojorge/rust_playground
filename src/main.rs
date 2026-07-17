enum Transition<S, D> {
    State(S),
    Data(D),
    Both(S, D),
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
        data: &Self::Data,
    ) -> Result<Transition<Self::State, Self::Data>, Self::Error>;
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
                        Ok(Transition::Data(Data { count: data.count - 1 }))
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
        let data_dump = serde_json::to_string(&data).unwrap();
        println!("[.] Current state: {state_dump}, current data: {data_dump}, processing...");
        match workflow.step(&state, &data) {
            Ok(Transition::State(next)) => {
                let next_dump = serde_json::to_string(&next).unwrap();
                println!("[+] Transition from state {state_dump} to {next_dump}");
                state = next;
            }
            Ok(Transition::Data(new_data)) => {
                let new_data_dump = serde_json::to_string(&new_data).unwrap();
                println!("[+] Data updated from {data_dump} to {new_data_dump}");
                data = new_data;
            }
            Ok(Transition::Both(_, _)) => {
                todo!()
            }
            Ok(Transition::None) => {
                println!("[-] State and data remain unchanged")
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
