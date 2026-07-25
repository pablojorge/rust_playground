mod flows;
pub mod workflow;

use workflow::registry::{PersistedWorkflow, RunnerRegistry, WorkflowsProcessor};

fn main() {
    let mut runners = RunnerRegistry::new();
    runners.register("vault_deposit", flows::vault_deposit::get_runner());
    runners.register("parent_flow", flows::nested_flows::get_runner());
    runners.register("withdrawal", flows::withdrawal::get_runner());

    let mut store = WorkflowsProcessor::new(runners);
    store.add(
        PersistedWorkflow::new(
            "vault_deposit".to_string(),
            flows::vault_deposit::State::Initial,
            flows::vault_deposit::Data { count: 3 },
        )
        .unwrap(),
    );
    store.add(
        PersistedWorkflow::new(
            "parent_flow".to_string(),
            flows::nested_flows::ParentState::Initial,
            flows::nested_flows::ParentData::default(),
        )
        .unwrap(),
    );
    store.add(
        PersistedWorkflow::new(
            "withdrawal".to_string(),
            flows::withdrawal::State::Initial,
            flows::withdrawal::Data {
                asset: "SOL".to_string(),
                amount: "1.1234".to_string(),
                raw_tx: None,
            },
        )
        .unwrap(),
    );

    loop {
        if !store.process() {
            println!("All processed!");
            break;
        }
    }
}
