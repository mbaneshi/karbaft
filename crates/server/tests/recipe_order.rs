//! `karb pack apply --recipe`: a recipe that cannot be read is refused before
//! the site is put together, so nothing is opened or changed.

#[tokio::test]
async fn a_bad_recipe_is_refused_before_the_site_is_opened() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("bad.json");
    std::fs::write(&file, r#"{"recipe": 9}"#).unwrap();
    let site = async { panic!("the site was opened") };
    let refused = karb_server::recipe::apply_cli(site, &file, false, false, false).await;
    assert!(refused.is_err());
}
