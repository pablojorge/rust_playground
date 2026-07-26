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
        flows::withdrawal::Withdrawal::new_flow("SOL".to_string(), "1.1234".to_string()).unwrap(),
    );
    repository.add::<flows::deallocation::Deallocation>(
        flows::deallocation::Deallocation::new_flow(
            flows::deallocation::Asset::Solana,
            "45.123".to_string(),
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
