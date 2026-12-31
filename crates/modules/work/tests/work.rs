use karb_core::sdk::json;
use karb_core::sdk::testkit::TestSite;
use karb_module_work::Work;

async fn site() -> TestSite {
    TestSite::new(vec![Box::new(Work)]).await
}

fn rule(title: &str) -> karb_core::sdk::Value {
    json!({"rule": "new_request", "key": "request:a1", "title": title, "kind": "call",
           "due": "2026-12-23", "about": "request", "about_id": "a1"})
}

fn system() -> karb_core::sdk::Actor {
    karb_core::sdk::Actor::job(&["work:system"])
}

#[tokio::test]
async fn a_rule_keeps_one_task_per_thing_and_never_reopens_a_finished_one() {
    let s = site().await;
    let run = |c: &'static str, v| {
        let s = &s;
        async move {
            s.run_as(&system(), c, v).await.unwrap()["changed"]
                .as_u64()
                .unwrap()
        }
    };
    assert_eq!(run("work.ensure", rule("تماس")).await, 1);
    assert_eq!(run("work.ensure", rule("تماس")).await, 0, "the same again");
    assert_eq!(
        run("work.ensure", rule("تماس، پیش‌نویس در صندوق است")).await,
        1
    );
    assert_eq!(s.list("work_task").await.len(), 1);
    let close = json!({"key": "request:a1", "state": "done"});
    assert_eq!(run("work.close", close.clone()).await, 1);
    assert_eq!(run("work.close", close).await, 0);
    assert_eq!(
        run("work.ensure", rule("تماس")).await,
        0,
        "a finished task stays"
    );
    assert_eq!(s.list("work_task").await[0]["data"]["state"], "done");
}

#[tokio::test]
async fn a_visitor_cannot_run_a_rule_and_the_log_holds_no_title() {
    let s = site().await;
    let visitor = s
        .run_as(&s.visitor(), "work.ensure", rule("تماس با مریم"))
        .await;
    assert!(visitor.is_err());
    s.run_as(&system(), "work.ensure", rule("تماس با مریم"))
        .await
        .unwrap();
    let id = s.list("work_task").await[0]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    for (_, after) in s.events(&id).await {
        assert!(!after.unwrap_or_default().contains("مریم"));
    }
}

#[tokio::test]
async fn a_second_task_with_the_same_key_is_refused_by_name() {
    let s = site().await;
    let task = json!({"data": {"title": "تماس", "due": "2026-12-23", "key": "made:up"}});
    s.run("work_task.create", task.clone()).await.unwrap();
    let refused = s.run("work_task.create", task).await.unwrap_err();
    assert!(format!("{refused:?}").contains("/data/key"), "{refused:?}");
    assert_eq!(s.list("work_task").await.len(), 1);
}
