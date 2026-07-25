mod flows;
pub mod workflow;

use workflow::registry::{PersistedWorkflow, RunnerRegistry, WorkflowsProcessor};

fn main() {
    let mut runners = RunnerRegistry::new();
    runners.register("deallocation", flows::deallocation::get_runner());
    runners.register("withdrawal", flows::withdrawal::get_runner());

    let mut store = WorkflowsProcessor::new(runners);
    store.add(
        1,
        "deallocation".to_string(),
        PersistedWorkflow::new(
            flows::deallocation::DeallocationParams {
                asset: "SOL".to_string(),
                amount: "45.123".to_string(),
            },
            flows::deallocation::DeallocationState::Initial,
            flows::deallocation::DeallocationData::default(),
        )
        .unwrap(),
    );
    // store.add(
    //     PersistedWorkflow::new(
    //         "withdrawal".to_string(),
    //         flows::withdrawal::Params {
    //             asset: "SOL".to_string(),
    //             amount: "1.1234".to_string(),
    //         },
    //         flows::withdrawal::State::Initial,
    //         flows::withdrawal::Data {
    //             counter: 0,
    //             raw_tx: None,
    //         },
    //     )
    //     .unwrap(),
    // );

    loop {
        if !store.process() {
            println!("All processed!");
            break;
        }
    }
}
