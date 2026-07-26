mod flows;
pub mod workflow;

use workflow::{
    persistence::WorkflowRepo, processor::WorkflowsProcessor, registry::RunnerRegistry,
};

fn main() {
    let mut runners = RunnerRegistry::new();
    runners.register::<flows::withdrawal::Withdrawal>();
    runners.register::<flows::deallocation::Deallocation>();

    let mut repository = WorkflowRepo::new();

    repository
        .new_flow::<_, flows::withdrawal::Withdrawal>(flows::withdrawal::Params {
            asset: "SOL".to_string(),
            amount: "1.1234".to_string(),
        })
        .unwrap();
    repository
        .new_flow::<_, flows::deallocation::Deallocation>(flows::deallocation::DeallocationParams {
            asset: flows::deallocation::Asset::Solana,
            amount: "45.123".to_string(),
        })
        .unwrap();

    let mut processor = WorkflowsProcessor::new(runners, repository);

    loop {
        if !processor.process() {
            println!("All processed!");
            break;
        }
    }

    processor.dump_logs(false).unwrap();
}
