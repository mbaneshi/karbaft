use ground_core::auth::{Actor, ActorKind};
use ground_core::policy::{Decision, Policy, RolePolicy};

fn actor(perms: &[&str]) -> Actor {
    Actor {
        sub: "1".into(),
        username: "u".into(),
        perms: perms.iter().map(|p| p.to_string()).collect(),
        kind: ActorKind::Human,
    }
}

#[test]
fn role_policy_denies_by_default() {
    let d = RolePolicy.check(&actor(&[]), "settings:write");
    assert!(matches!(d, Decision::Deny { .. }));
}

#[test]
fn role_policy_wildcards() {
    for perms in [["*:*"], ["settings:*"]] {
        assert_eq!(
            RolePolicy.check(&actor(&perms), "settings:write"),
            Decision::Allow
        );
    }
    assert!(matches!(
        RolePolicy.check(&actor(&["content:*"]), "settings:write"),
        Decision::Deny { .. }
    ));
}
