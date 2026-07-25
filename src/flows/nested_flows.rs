use crate::workflow::{
    Transition, Workflow, WorkflowRunner, build_runner,
    nested::{NestedFlow, NestedTransition},
};

struct ParentFlow;

#[derive(serde::Serialize, serde::Deserialize)]
pub enum ParentData {
    ChildData(NestedFlow),
}

impl Default for ParentData {
    fn default() -> Self {
        ParentData::ChildData(Default::default())
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
pub enum ParentState {
    Initial,
    WaitingChild,
    Done,
}

impl Workflow for ParentFlow {
    type State = ParentState;
    type Data = ParentData;
    type Error = anyhow::Error;

    fn new() -> Self {
        Self
    }

    fn step(
        &self,
        state: &Self::State,
        data: &Self::Data,
    ) -> Result<Transition<Self::State, Self::Data>, Self::Error> {
        match (state, data) {
            (ParentState::Initial, _) => {
                println!("Starting nested flow FlavorA");
                Ok(Transition::Both(
                    ParentState::WaitingChild,
                    ParentData::ChildData(NestedFlow::new(
                        FlavorAState::Initial,
                        FlavorAData { counter: 4 },
                    )?),
                ))
            }
            (ParentState::WaitingChild, ParentData::ChildData(flow)) => {
                let runner = build_runner::<FlavorA>();
                Ok(match flow.step(runner.as_ref())? {
                    NestedTransition::Next(nested_flow) => {
                        Transition::Data(ParentData::ChildData(nested_flow))
                    }
                    NestedTransition::None => Transition::None,
                    NestedTransition::Final => Transition::State(ParentState::Done),
                })
            }
            (ParentState::Done, _) => {
                println!("Child flow finished!");
                Ok(Transition::Final)
            }
        }
    }
}

pub fn get_runner() -> Box<dyn WorkflowRunner> {
    build_runner::<ParentFlow>()
}

#[derive(serde::Serialize, serde::Deserialize)]
enum FlavorAState {
    Initial,
    Step1,
    Step2,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct FlavorAData {
    counter: u32,
}

struct FlavorA;

impl Workflow for FlavorA {
    type State = FlavorAState;
    type Data = FlavorAData;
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
            FlavorAState::Initial => {
                println!("FlavorA initial!");
                Ok(Transition::State(FlavorAState::Step1))
            }
            FlavorAState::Step1 => {
                println!("FlavorA Step 1");
                if data.counter > 0 {
                    Ok(Transition::Data(FlavorAData {
                        counter: data.counter - 1,
                    }))
                } else {
                    Ok(Transition::State(FlavorAState::Step2))
                }
            }
            FlavorAState::Step2 => {
                println!("FlavorA Step 2");
                Ok(Transition::Final)
            }
        }
    }
}
