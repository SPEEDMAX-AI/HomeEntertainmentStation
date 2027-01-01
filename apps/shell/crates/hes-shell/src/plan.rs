//! Which of an `ActionPlan`'s steps this shell runs, and when (WIRE-V0.1 §4.2).
//!
//! The shell only ever runs steps bound to itself; the hub runs the rest (CONTRACT §1.2).
//! `when: after:sN` refers to **`sN`'s step id**, not to the previous step: the step waits until
//! `sN` succeeded. If `sN` fails, `onStepFailure` decides - `abort` stops the plan, `continue`
//! skips the steps that depend on it. A dependency is at most one hop and may not loop, so a
//! linear walk is enough.

use std::collections::HashMap;

use hes_client::{ActionPlan, Step, StepFailure};

/// Why a plan cannot be run as written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanError {
    /// `after:sN` names a step id the plan does not contain.
    UnknownDependency { step: String, after: String },
    /// Two steps wait on each other, or a step waits on itself.
    Cycle { step: String },
    /// `sN` itself waits on something: more than one hop.
    ChainTooLong { step: String, after: String },
    /// The same step id appears twice.
    DuplicateId(String),
}

/// Checks the shape of the plan: unique step ids, `after:sN` names an existing step, no step
/// depends on another step that itself waits (`when` chains longer than one hop), and nothing
/// loops.
pub fn validate(plan: &ActionPlan) -> Result<(), PlanError> {
    let mut by_id: HashMap<&str, &Step> = HashMap::new();
    for step in &plan.steps {
        if by_id.insert(step.id.as_str(), step).is_some() {
            return Err(PlanError::DuplicateId(step.id.clone()));
        }
    }
    for step in &plan.steps {
        let Some(after) = step.when.after_id() else {
            continue;
        };
        let Some(dependency) = by_id.get(after) else {
            return Err(PlanError::UnknownDependency {
                step: step.id.clone(),
                after: after.to_string(),
            });
        };
        if after == step.id {
            return Err(PlanError::Cycle { step: step.id.clone() });
        }
        if dependency.when.after_id().is_some() {
            return Err(PlanError::ChainTooLong {
                step: step.id.clone(),
                after: after.to_string(),
            });
        }
    }
    Ok(())
}

/// Runs a plan's shell-side steps. One instance per confirmed item.
pub struct StepRunner {
    /// Step id -> did it succeed.
    finished: HashMap<String, bool>,
    /// Set once a failure with `onStepFailure: abort` ended the plan.
    aborted: bool,
}

impl StepRunner {
    pub fn new() -> Self {
        Self { finished: HashMap::new(), aborted: false }
    }

    pub fn aborted(&self) -> bool {
        self.aborted
    }

    /// True when this step is the shell's to run and its dependency (if any) has succeeded.
    /// A step whose dependency failed is skipped; a step with no dependency runs now.
    pub fn should_run(&self, step: &Step) -> bool {
        if self.aborted || !step.is_self() {
            return false;
        }
        match step.when.after_id() {
            None => true,
            Some(after) => self.finished.get(after).copied() == Some(true),
        }
    }

    /// Records how a step went. Returns whether the plan goes on (`onStepFailure: abort` ends it).
    pub fn finish(&mut self, plan: &ActionPlan, step_id: &str, ok: bool) -> bool {
        self.finished.insert(step_id.to_string(), ok);
        if !ok && plan.on_step_failure == StepFailure::Abort {
            self.aborted = true;
        }
        !self.aborted
    }
}

impl Default for StepRunner {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hes_client::{ActionKind, Session, StepWhen};

    fn step(id: &str, target: &str, when: StepWhen) -> Step {
        Step {
            id: id.into(),
            target: target.into(),
            op: "play".into(),
            when,
            timeout_ms: 15_000,
            params: serde_json::Value::Null,
            on_failure: None,
        }
    }

    fn plan(steps: Vec<Step>, on_step_failure: StepFailure) -> ActionPlan {
        ActionPlan {
            plan_id: "p1".into(),
            action: ActionKind::Play,
            item_id: "item-1".into(),
            item_kind: "movie".into(),
            issued_at: "2027-01-01T12:00:00Z".into(),
            expires_at: "2027-01-01T12:00:30Z".into(),
            session: Some(Session {
                session_id: "s1".into(),
                mode: "new".into(),
                replaces: None,
                controller: None,
                focus_device: None,
                return_to: None,
            }),
            steps,
            on_step_failure,
            ui: Default::default(),
        }
    }

    #[test]
    fn only_self_steps_run_and_a_dependency_waits_for_its_own_id() {
        let plan = plan(
            vec![
                step("open", "self", StepWhen::Immediate),
                step("play", "self", StepWhen::After("open".into())),
                step("input", "tv-1", StepWhen::Immediate),
            ],
            StepFailure::Abort,
        );
        validate(&plan).expect("a one-hop chain is valid");
        let mut runner = StepRunner::new();
        assert!(runner.should_run(&plan.steps[0]));
        assert!(!runner.should_run(&plan.steps[1]), "waits for `open`");
        assert!(!runner.should_run(&plan.steps[2]), "another device's step is not ours");

        assert!(runner.finish(&plan, "open", true));
        assert!(runner.should_run(&plan.steps[1]));
    }

    #[test]
    fn a_failed_dependency_skips_its_dependent_and_abort_ends_the_plan() {
        let steps = vec![
            step("open", "self", StepWhen::Immediate),
            step("play", "self", StepWhen::After("open".into())),
            step("extra", "self", StepWhen::Immediate),
        ];
        let abort = plan(steps.clone(), StepFailure::Abort);
        let mut runner = StepRunner::new();
        assert!(!runner.finish(&abort, "open", false), "abort: stop here");
        assert!(runner.aborted());
        assert!(!runner.should_run(&abort.steps[1]));
        assert!(!runner.should_run(&abort.steps[2]), "abort ends the whole plan");

        let keep_going = plan(steps, StepFailure::Continue);
        let mut runner = StepRunner::new();
        assert!(runner.finish(&keep_going, "open", false), "continue: carry on");
        assert!(!runner.should_run(&keep_going.steps[1]), "dependent step is skipped");
        assert!(runner.should_run(&keep_going.steps[2]), "independent step still runs");
    }

    #[test]
    fn a_dependency_must_name_a_real_step_and_may_not_chain_or_loop() {
        let unknown = plan(vec![step("play", "self", StepWhen::After("nope".into()))], StepFailure::Abort);
        assert_eq!(
            validate(&unknown),
            Err(PlanError::UnknownDependency { step: "play".into(), after: "nope".into() })
        );

        // a -> b -> c is two hops; only one is allowed.
        let chain = plan(
            vec![
                step("a", "self", StepWhen::Immediate),
                step("b", "self", StepWhen::After("a".into())),
                step("c", "self", StepWhen::After("b".into())),
            ],
            StepFailure::Abort,
        );
        assert_eq!(
            validate(&chain),
            Err(PlanError::ChainTooLong { step: "c".into(), after: "b".into() })
        );

        let looped = plan(
            vec![
                step("a", "self", StepWhen::After("b".into())),
                step("b", "self", StepWhen::After("a".into())),
            ],
            StepFailure::Abort,
        );
        // Every step waits on another step that waits, so the chain check catches it before the
        // loop can be followed.
        assert!(matches!(validate(&looped), Err(PlanError::ChainTooLong { .. })));

        let itself = plan(vec![step("a", "self", StepWhen::After("a".into()))], StepFailure::Abort);
        assert_eq!(validate(&itself), Err(PlanError::Cycle { step: "a".into() }));
    }
}
