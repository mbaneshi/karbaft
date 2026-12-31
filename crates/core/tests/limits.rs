//! What an address is answered by the limits of its module.

use async_trait::async_trait;
use karb_core::address::{Address, Answer, Declared, Refuse, Request, Who};
use karb_core::auth::Actor;
use karb_core::clock::Clock;
use karb_core::command::Commands;
use karb_core::ctx::Ctx;
use karb_core::policy::RolePolicy;
use std::sync::{Arc, Mutex};
use std::time::Duration;

struct Here;

#[async_trait]
impl Address for Here {
    fn path(&self) -> &'static str {
        "/here"
    }
    fn who(&self) -> Who {
        Who::Visitor("aa:see")
    }
    async fn answer(&self, _: Request) -> Result<Answer, Refuse> {
        Err(Refuse::NotFound)
    }
}

struct At(Mutex<chrono::DateTime<chrono::Utc>>);

impl Clock for At {
    fn now(&self) -> chrono::DateTime<chrono::Utc> {
        *self.0.lock().unwrap()
    }
}

fn site() -> (Declared, Arc<At>) {
    let declared = Declared::of(Arc::new(Here));
    let limits = declared.limits();
    limits.declare("one", 1, Duration::from_secs(60));
    limits.declare("two", 2, Duration::from_secs(600));
    limits.declare("none", 0, Duration::from_secs(5));
    let start = "2026-12-31T00:00:00Z".parse().unwrap();
    (declared, Arc::new(At(Mutex::new(start))))
}

fn request(declared: &Declared, clock: &Arc<At>) -> Request {
    let ctx = Ctx {
        lang: None,
        actor: Actor::visitor(vec!["aa:see".to_owned()]),
        clock: clock.clone(),
        ids: Arc::new(karb_core::ids::UuidV7),
        cause: None,
    };
    let commands = Arc::new(Commands::new(Arc::new(RolePolicy)));
    let reads = sqlx::SqlitePool::connect_lazy("sqlite::memory:").unwrap();
    declared.request(ctx, commands, reads, "")
}

fn later(clock: &At, secs: i64) {
    *clock.0.lock().unwrap() += chrono::TimeDelta::seconds(secs);
}

fn wait(refused: Result<karb_core::limits::Used, Refuse>) -> u64 {
    match refused.err() {
        Some(Refuse::Full(wait)) => wait.as_secs(),
        other => panic!("{other:?}"),
    }
}

#[tokio::test]
async fn full_until_the_window_ends_and_a_use_given_back_is_free() {
    let (d, clock) = site();
    let r = request(&d, &clock);
    let _kept = r.limit(&[("one", "a")]).unwrap();
    assert_eq!(wait(r.limit(&[("one", "a")])), 60);
    let _other_key = r.limit(&[("one", "b")]).unwrap();
    later(&clock, 61);
    r.limit(&[("one", "a")]).unwrap().give_back();
    let _again = r.limit(&[("one", "a")]).unwrap();
    assert_eq!(wait(r.limit(&[("none", "a")])), 5);
}

#[tokio::test]
async fn several_at_once_are_all_or_none_and_the_longest_wait_is_told() {
    let (d, clock) = site();
    let r = request(&d, &clock);
    let _a = r.limit(&[("two", "a"), ("one", "a")]).unwrap();
    assert_eq!(wait(r.limit(&[("two", "a"), ("one", "a")])), 60);
    // The refusal took nothing from "two".
    let _b = r.limit(&[("two", "a")]).unwrap();
    assert_eq!(wait(r.limit(&[("one", "a"), ("two", "a")])), 600);
    let same_twice = r.limit(&[("two", "c"), ("two", "c"), ("two", "c")]);
    assert_eq!(wait(same_twice), 600);
    let _whole = r.limit(&[("two", "c"), ("two", "c")]).unwrap();
}

#[tokio::test]
async fn an_unknown_name_fails_and_takes_nothing() {
    let (d, clock) = site();
    let r = request(&d, &clock);
    let failed = r.limit(&[("one", "a"), ("nine", "a")]);
    assert!(matches!(failed.err(), Some(Refuse::Failed(_))));
    let _free = r.limit(&[("one", "a")]).unwrap();
}

#[tokio::test]
async fn a_full_limit_refuses_a_new_key_until_old_ones_end() {
    let (d, clock) = site();
    let r = request(&d, &clock);
    for i in 0..10_000 {
        let _used = r.limit(&[("one", &i.to_string())]).unwrap();
    }
    assert_eq!(wait(r.limit(&[("one", "new")])), 60);
    later(&clock, 61);
    d.limits().forget(clock.now());
    let _room = r.limit(&[("one", "new")]).unwrap();
}

#[tokio::test]
async fn a_caller_is_a_key_that_shows_no_address() {
    let (d, clock) = site();
    let mut a = request(&d, &clock);
    let mut b = request(&d, &clock);
    a.called_from("203.0.113.7");
    b.called_from("203.0.113.7");
    assert_eq!(a.caller(), b.caller());
    b.called_from("203.0.113.8");
    assert_ne!(a.caller(), b.caller());
    // A key is random at every start, so only a whole address may be looked
    // for: a part of one turns up by chance.
    let hex = |bytes: &[u8]| bytes.iter().map(|b| format!("{b:02x}")).collect::<String>();
    for n in 100..200_u8 {
        let octets = [198, 151, n, 213];
        let address = octets.map(|o| o.to_string()).join(".");
        let forms = [
            address.clone(),
            address.replace('.', ""),
            hex(&octets),
            hex(address.as_bytes()),
        ];
        a.called_from(&address);
        let key = a.caller();
        assert!(key.bytes().all(|c| c.is_ascii_hexdigit()), "{key}");
        for form in &forms {
            assert!(!key.contains(form), "the key holds {form}");
        }
    }
}

#[tokio::test]
#[should_panic(expected = "has no window")]
async fn a_window_of_zero_stops_the_start() {
    site().0.limits().declare("zero", 1, Duration::ZERO);
}

#[tokio::test]
async fn an_empty_key_is_an_error_and_takes_nothing() {
    let (d, clock) = site();
    let r = request(&d, &clock);
    // A request the server has not told of its caller has no key.
    for asks in [
        [("two", "a"), ("one", r.caller())],
        [("one", ""), ("two", "a")],
    ] {
        assert!(matches!(r.limit(&asks).err(), Some(Refuse::Failed(_))));
    }
    let _both = r.limit(&[("two", "a"), ("two", "a")]).unwrap();
}

#[tokio::test]
async fn the_wait_is_rounded_up() {
    let (d, clock) = site();
    let r = request(&d, &clock);
    let _used = r.limit(&[("one", "a")]).unwrap();
    *clock.0.lock().unwrap() += chrono::TimeDelta::milliseconds(58_500);
    assert_eq!(wait(r.limit(&[("one", "a")])), 2);
}

#[tokio::test]
async fn of_many_at_once_exactly_the_number_pass() {
    let (d, clock) = site();
    d.limits().declare("ten", 10, Duration::from_secs(60));
    let passed: usize = std::thread::scope(|threads| {
        let asked: Vec<_> = (0..64)
            .map(|_| {
                let r = request(&d, &clock);
                threads.spawn(move || usize::from(r.limit(&[("ten", "site")]).is_ok()))
            })
            .collect();
        asked.into_iter().map(|t| t.join().unwrap()).sum()
    });
    assert_eq!(passed, 10);
}

#[tokio::test]
#[should_panic(expected = "declared twice")]
async fn a_name_given_twice_stops_the_start() {
    site().0.limits().declare("one", 3, Duration::from_secs(1));
}
