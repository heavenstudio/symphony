//! Check a project's execution adapter across a worker change, without a board.
//! See docs/engineering/EXECUTION_ADAPTER.md. These are fixed test grants, never
//! credentials for a service. Keep the first reply away from the second worker.

use std::io;
use symphony_plugin::execution::{
    AttemptId, AttemptRef, Authorization, Call, CallLimit, Capabilities, ContentRef, Input,
    Operation, OperationIdentity, Outcome, Principal, PrincipalKind, Profile, Request, Scope,
    wire::{Answer, Envelope},
};

fn requests() -> (Profile, [Envelope; 2]) {
    let scope = Scope::new("project".into(), "board".into());
    let mut capabilities = Capabilities::default();
    capabilities.operations = vec![Operation::Start, Operation::Reconcile];
    let profile = Profile::new(scope.clone(), "fixture".into(), capabilities);
    let attempt = AttemptRef::new(scope, "check".into(), AttemptId::new([1; 16]));
    let input = Input::new(
        "revision-1".into(),
        "digest-1".into(),
        "commit-1".into(),
        ContentRef::new("manifest-1".into(), "manifest-digest-1".into()),
    );
    let original = OperationIdentity::new(
        attempt.clone(),
        profile.configuration.clone(),
        input.digest.clone(),
        "start-1".into(),
        Operation::Start,
        1,
    );
    let envelope = |worker: &str, fence, request: Request| {
        let grant = Authorization::from_host(
            Principal::new(PrincipalKind::Service, "host".into(), worker.into()),
            attempt.clone(),
            request.operation(),
            "policy-1".into(),
        );
        let caller = Principal::new(PrincipalKind::Agent, "host".into(), "executor".into());
        let call = Call::new(original.clone().with_epochs(fence, 1), caller, request);
        Envelope::new(grant, call, CallLimit::new(10_000).unwrap())
    };
    let first = envelope("first", 1, Request::Start { input });
    let next = envelope("next", 2, Request::Reconcile { resource: None });
    (profile, [first, next])
}

fn check([accepted, found]: [Answer; 2]) -> Result<(), &'static str> {
    let (profile, [first, next]) = requests();
    let Outcome::Accepted(start) = first.accept(&profile, accepted) else {
        return Err("expected an accepted start");
    };
    let Outcome::Found(recovered) = next.accept(&profile, found) else {
        return Err("the new worker did not recover the start");
    };
    // Neither envelope alone knows which generation the other answer named.
    if recovered.resource != start.resource {
        return Err("the new worker found a different resource or generation");
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    match std::env::args().nth(1).as_deref() {
        None => println!("{}", serde_json::to_string(&requests().1)?),
        Some("check") => check(serde_json::from_reader(io::stdin().lock())?)?,
        _ => return Err("usage: lost_start [check]".into()),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use symphony_plugin::execution::{Receipt, Resource, ResourceId, Unknown};

    fn answers() -> [Answer; 2] {
        let (_, [first, next]) = requests();
        let answer = |request: Envelope, outcome: fn(Receipt) -> Outcome| {
            let id = request.call.identity;
            let resource = Resource::new(
                id.attempt.clone(),
                id.configuration.clone(),
                ResourceId::new("job".into()),
                "v1".into(),
            );
            let receipt = Receipt::new(id.clone(), resource, "receipt".into());
            Answer::new(id, outcome(receipt))
        };
        [
            answer(first, Outcome::Accepted),
            answer(next, Outcome::Found),
        ]
    }

    #[test]
    fn a_fresh_worker_recovers_the_same_resource() {
        let [first, next] = requests().1;
        assert_eq!(first.call.identity.key, next.call.identity.key);
        assert_ne!(
            first.call.identity.fencing_epoch,
            next.call.identity.fencing_epoch
        );
        assert_eq!(check(answers()), Ok(()));
    }

    #[test]
    fn a_valid_reply_for_a_different_generation_fails_the_pair() {
        let mut pair = answers();
        let Outcome::Found(receipt) = &mut pair[1].outcome else {
            unreachable!()
        };
        receipt.resource.generation = "v2".into();
        assert_eq!(
            check(pair),
            Err("the new worker found a different resource or generation")
        );
    }

    #[test]
    fn a_stale_answer_or_an_inconclusive_lookup_does_not_pass() {
        let [first, next] = answers();
        let mut stale = next.clone();
        stale.identity = first.identity.clone();
        assert!(check([first.clone(), stale]).is_err());
        let unknown = Answer::new(next.identity, Outcome::Unknown(Unknown::Visibility));
        assert!(check([first, unknown]).is_err());
    }
}
