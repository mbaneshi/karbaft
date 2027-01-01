//! Each area registers its commands in its own function, so that two new ones
//! do not change the same lines of `build_parts`.

fn build_parts() -> &'static str {
    let source = include_str!("../src/app.rs");
    let from = source.find("async fn build_parts(").unwrap();
    &source[from..from + source[from..].find("\n}\n").unwrap()]
}

#[test]
fn build_parts_registers_no_command_itself() {
    assert!(
        !build_parts().contains("commands.register("),
        "give the area a `register_commands` function beside what it registers, \
         and call it between the `registration` marks"
    );
}

#[test]
fn the_registration_calls_are_sorted_by_path() {
    let parts = build_parts();
    let (_, block) = parts.split_once("// registration: start").unwrap();
    let (block, _) = block.split_once("// registration: end").unwrap();
    // The path of each call: `crate::<area>::register…(`.
    let calls: Vec<&str> = block
        .split("crate::")
        .skip(1)
        .filter_map(|rest| rest.split_once('(').map(|(path, _)| path))
        .filter(|path| path.contains("::register"))
        .collect();
    // An area leaves the marks when it becomes a built-in part, when the
    // kernel registers what was the kernel's, or when the engine does.
    let now = [
        "part!(\"",
        "inbound_work::Process {",
        " Gate::register_commands(",
        " settings.register_commands(",
        // The follow-up scan is the engine's.
        "karb_engine::proactive::register(",
    ];
    let gone: usize = now.iter().map(|n| parts.matches(n).count()).sum();
    assert!(
        calls.len() + gone > 10,
        "the marks hold the calls: {calls:?}"
    );
    let mut sorted = calls.clone();
    sorted.sort_unstable();
    assert_eq!(calls, sorted, "put a new call in its place by path");
}
