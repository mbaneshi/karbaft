//! `db.files()`: what a module's command may do with the site's files, and
//! what it may not.

use karb_core::sdk::{
    Address, Answer, Autonomy, Command, CommandError, Db, KeyHolder, ModuleBuilder, Refuse,
    Request, Who, async_trait,
};
use karb_core::{auth::Actor, config::Config, ctx::Ctx, module::Module};
use karb_files::{Kind, SITE_SUBJECT};
use karb_server::app::{AppState, build_state};
use serde_json::{Value, json};

/// Keeps `keep`, takes back `drop` (or, with none, what it kept when `undo`),
/// and reads the picture `picture`: what each said.
struct Handle(Db);

#[async_trait]
impl Command for Handle {
    const NAME: &'static str = "shelf.handle";
    const DESCRIPTION: &'static str = "Handles files.";
    const PERMISSION: &'static str = "shelf:use";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = Value;
    type Output = Value;
    async fn execute(&self, ctx: &Ctx, input: Value) -> Result<Value, CommandError> {
        let mut files = self.0.files()?;
        let mut out = json!({});
        let mut kept = None;
        if let Some(text) = input["keep"].as_str() {
            let bytes = text.as_bytes().to_vec();
            out["keep"] = match files.keep(ctx, "یادداشت.txt", "text/plain", bytes).await {
                Ok(file) => {
                    kept = Some(file.id.clone());
                    json!({"id": file.id, "name": file.name, "size": file.size})
                }
                Err(e) => json!([e.status, e.code]),
            };
        }
        let drop = input["drop"].as_str().map(str::to_owned);
        if let Some(id) = drop.or(kept.filter(|_| input["undo"] == true)) {
            out["drop"] = match files.take_back(ctx, &id).await {
                Ok(()) => json!("gone"),
                Err(e) => json!([e.status, e.code]),
            };
        }
        if let Some(id) = input["picture"].as_str() {
            let max = input["max"].as_u64().unwrap_or(1 << 20);
            out["picture"] = match files.picture(id, max).await {
                Ok(bytes) => json!(bytes.len()),
                Err(e) => json!([e.status, e.code]),
            };
        }
        Ok(out)
    }
}

/// An address for a key: what its handle says of the files, in place of a key.
struct Keyed;

#[async_trait]
impl Address for Keyed {
    fn path(&self) -> &'static str {
        "/v1/shelf/keyed"
    }
    fn who(&self) -> Who {
        Who::Key
    }
    async fn key(
        &self,
        db: &Db,
        _now: chrono::DateTime<chrono::Utc>,
        _token: &str,
    ) -> Result<Option<KeyHolder>, CommandError> {
        // Known to the site, and not handed to this handle.
        assert!(db.has("files"));
        db.files().map(|_| None)
    }
    async fn answer(&self, _: Request) -> Result<Answer, Refuse> {
        Err(Refuse::NotFound)
    }
}

struct Shelf;

impl Module for Shelf {
    fn manifest(&self) -> &'static str {
        "id = \"shelf\"\nversion = \"0.1.0\"\nlabel = \"x\"\nkernel = \">=0.1\"\n"
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.command_with(Handle);
        m.address(Keyed);
    }
}

async fn site(cap: u64) -> (AppState, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let mut config = Config::minimal(dir.path());
    config.storage.site_cap_bytes = cap;
    let modules: Vec<Box<dyn Module>> = vec![Box::new(Shelf)];
    let state = build_state(config, modules, Default::default()).await;
    (state.unwrap(), dir)
}

async fn handle(state: &AppState, rights: &[&str], input: Value) -> Value {
    let ctx = Ctx::system(Actor::job(rights));
    let out = state.commands.run(&ctx, "shelf.handle", input).await;
    out.unwrap()
}

async fn count(state: &AppState) -> u64 {
    let storage = &state.files.storage;
    storage.count_of(SITE_SUBJECT).await.unwrap()
}

const BOTH: [&str; 2] = ["shelf:use", "storage:write"];

#[tokio::test]
async fn a_file_is_kept_with_the_second_right_and_within_the_sites_room() {
    let (state, _dir) = site(10).await;
    // The command's own right is not enough.
    let out = handle(&state, &["shelf:use"], json!({"keep": "سلام"})).await;
    assert_eq!(out["keep"], json!([403, "auth.forbidden"]));
    assert_eq!(count(&state).await, 0);
    let out = handle(&state, &BOTH, json!({"keep": "12345678"})).await;
    assert_eq!(out["keep"]["size"], 8);
    let out = handle(&state, &BOTH, json!({"keep": "123"})).await;
    assert_eq!(out["keep"], json!([507, "storage.site_full"]));
    assert_eq!(count(&state).await, 1);
}

#[tokio::test]
async fn only_what_this_run_kept_can_be_taken_back() {
    let (state, _dir) = site(0).await;
    let out = handle(&state, &BOTH, json!({"keep": "a", "undo": true})).await;
    assert_eq!(out["drop"], "gone");
    assert_eq!(count(&state).await, 0);
    let id = handle(&state, &BOTH, json!({"keep": "a"})).await["keep"]["id"].clone();
    // An earlier run's, and one that is not there, look the same.
    for id in [id, json!("nothing")] {
        let out = handle(&state, &BOTH, json!({"drop": id})).await;
        assert_eq!(out["drop"], json!([404, "storage.not_found"]));
    }
    assert_eq!(count(&state).await, 1);
}

#[tokio::test]
async fn only_a_public_picture_can_be_read() {
    let (state, _dir) = site(0).await;
    let ctx = Ctx::system(Actor::job(&["storage:write"]));
    let mut png = std::io::Cursor::new(Vec::new());
    image::DynamicImage::new_rgb8(4, 4)
        .write_to(&mut png, image::ImageFormat::Png)
        .unwrap();
    let png = png.into_inner();
    let put = async |subject: &str, kind| {
        let storage = &state.files.storage;
        let file = storage.put_small(&ctx, subject, kind, "a.png", "image/png", png.clone());
        file.await.unwrap().id
    };
    let (shown, private) = (
        put(SITE_SUBJECT, Kind::Media).await,
        put(SITE_SUBJECT, Kind::File).await,
    );
    let chat = put("chat:somebody", Kind::File).await;
    let see = async |id: &str, max: u64| {
        let asked = json!({"picture": id, "max": max});
        handle(&state, &["shelf:use"], asked).await["picture"].clone()
    };
    assert!(see(&shown, 1 << 20).await.as_u64().is_some_and(|n| n > 0));
    assert_eq!(see(&shown, 3).await[0], 422);
    for id in [&private, &chat] {
        assert_eq!(see(id, 1 << 20).await, json!([404, "storage.not_found"]));
    }
}

/// Its writes need no event, so it may not keep a file, which has one.
#[tokio::test]
async fn an_address_for_a_key_is_handed_no_files() {
    let (state, _dir) = site(0).await;
    let all = state.modules.addresses();
    let (_, keyed) = all.iter().find(|(_, a)| a.who == Who::Key).unwrap();
    let refused = keyed.key(state.clock.now(), "made up").await.err();
    let missing = matches!(&refused, Some(CommandError::CapabilityMissing(c)) if c == "files");
    assert!(missing, "{refused:?}");
}
