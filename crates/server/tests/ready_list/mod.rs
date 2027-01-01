/// The rights of the ready role `name` in a full build, from `ready_roles.txt`.
pub fn role(name: &str) -> Vec<&'static str> {
    include_str!("../ready_roles.txt")
        .lines()
        .filter_map(|l| l.split_once(' '))
        .filter(|(role, _)| *role == name)
        .map(|(_, right)| right)
        .collect()
}
