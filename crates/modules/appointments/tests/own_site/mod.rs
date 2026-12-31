//! A test site with booking on it, and the module's own [`Db`]: what the
//! server's direct calls read through.

use karb_core::sdk::testkit::TestSite;
use karb_core::sdk::{
    Autonomy, Command, CommandError, Ctx, Db, Module, ModuleBuilder, Value, async_trait,
};
use karb_module_appointments::Appointments;
use std::sync::{Arc, OnceLock};

/// Booking itself, handing its `Db` out as it registers.
struct Open(Arc<OnceLock<Db>>);

/// Only there because a module gets its `Db` through a command.
struct Nothing;

#[async_trait]
impl Command for Nothing {
    const NAME: &'static str = "appointment.nothing";
    const DESCRIPTION: &'static str = "Nothing.";
    const PERMISSION: &'static str = "appointment:system";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = Value;
    type Output = Value;
    async fn execute(&self, _: &Ctx, _: Value) -> Result<Value, CommandError> {
        Ok(Value::Null)
    }
}

impl Module for Open {
    fn manifest(&self) -> &'static str {
        Appointments.manifest()
    }
    fn register(&self, m: &mut ModuleBuilder) {
        Appointments.register(m);
        let out = self.0.clone();
        m.command_with(move |db| {
            out.set(db).ok().expect("registered once");
            Nothing
        });
    }
}

pub async fn site() -> (TestSite, Db) {
    let db = Arc::new(OnceLock::new());
    let s = TestSite::new(vec![Box::new(Open(db.clone()))]).await;
    let db = db.get().expect("booking registered").clone();
    (s, db)
}
