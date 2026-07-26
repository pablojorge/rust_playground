mod flows;
pub mod workflow;

use workflow::{
    PersistedWorkflow, persistence::WorkflowRepo, processor::WorkflowsProcessor,
    registry::RunnerRegistry,
};

fn main() {
    let mut runners = RunnerRegistry::new();
    runners.register::<flows::withdrawal::Withdrawal>();
    runners.register::<flows::deallocation::Deallocation>();

    let mut repository = WorkflowRepo::new();

    repository.add::<flows::withdrawal::Withdrawal>(
        PersistedWorkflow::new(
            flows::withdrawal::Params {
                asset: "SOL".to_string(),
                amount: "1.1234".to_string(),
            },
            flows::withdrawal::State::Initial,
        )
        .unwrap(),
    );
    repository.add::<flows::deallocation::Deallocation>(
        PersistedWorkflow::new(
            flows::deallocation::DeallocationParams {
                asset: flows::deallocation::Asset::Solana,
                amount: "45.123".to_string(),
            },
            flows::deallocation::DeallocationState::Initial,
        )
        .unwrap(),
    );

    let mut processor = WorkflowsProcessor::new(runners, repository);

    loop {
        if !processor.process() {
            println!("All processed!");
            break;
        }
    }

    processor.dump_logs(false).unwrap();
}
