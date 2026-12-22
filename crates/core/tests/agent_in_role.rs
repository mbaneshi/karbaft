//! `Actor::agent_in_role`: the one place that decides what an agent in a
//! role may do for the person it acts for.

use karb_core::auth::{Actor, ActorKind};

fn human(perms: &[&str]) -> Actor {
    Actor {
        sub: "u1".into(),
        username: "mina".into(),
        perms: perms.iter().map(|p| (*p).to_owned()).collect(),
        kind: ActorKind::Human,
    }
}

fn allowed(perms: &[&str]) -> Vec<String> {
    perms.iter().map(|p| (*p).to_owned()).collect()
}

#[test]
fn it_holds_only_what_is_allowed_and_the_owner_holds() {
    let owner = human(&["lead:read", "lead:update", "page:*"]);
    let a = Actor::agent_in_role(
        &owner,
        "follow_up",
        &allowed(&["lead:read", "sms:send", "page:update", "lead:read"]),
    );
    assert_eq!(a.kind, ActorKind::Agent);
    assert_eq!(
        (a.sub.as_str(), a.username.as_str()),
        ("agent:follow_up", "agent:follow_up")
    );
    // Exact strings, each once: `sms:send` is not the owner's, `lead:update`
    // was not allowed.
    assert_eq!(a.perms, ["lead:read", "page:update"]);
    assert!(!a.can("lead:update") && !a.can("sms:send") && !a.can("page:delete"));
}

#[test]
fn it_never_holds_a_wildcard_or_a_grant_to_decide() {
    let owner = human(&["*:*"]);
    let a = Actor::agent_in_role(
        &owner,
        "reviewer",
        &allowed(&[
            "*:*",
            "lead:*",
            "lead:read",
            "changeset:approve",
            "proposal:decide",
        ]),
    );
    assert_eq!(a.perms, ["lead:read"]);
}

#[test]
fn an_owner_with_nothing_lends_nothing() {
    let a = Actor::agent_in_role(&Actor::system(), "any", &allowed(&["lead:read"]));
    assert!(a.perms.is_empty());
    assert_eq!(a.kind, ActorKind::Agent);
}
