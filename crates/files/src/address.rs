//! The addresses of the files service. It registers as a shared program:
//! always built in, with no switch.
//!
//! Three kinds: links anyone opens (`/media/{id}`, `/s/{token}`), the files
//! under `/v1/storage` for a signed-in person ([`person`]), and the same for a
//! customer of the site, who has their own alone ([`own`]). A customer's stand
//! under a path nobody outside can ask: the host leads them there. `POST
//! /v1/storage/small`, whose bytes pass through the server, is the host's.

use crate::{Caller, MEMBER_LIMITS, Sees, Storage, StorageError, SubjectRefused};
use karb_core::asked::Asked;
use karb_core::capability::files::FilesRefused;
use karb_core::sdk::{
    Address, Answer, CommandError, FieldErrors, Method, Module, ModuleBuilder, Refuse, Request,
    Takes, Who, async_trait,
};
use std::str::FromStr;
use std::sync::Arc;

mod own;
mod person;

/// Where a customer's addresses stand; the host knows it by this name.
pub const OWN: &str = "/v1/storage/own";

pub struct Files {
    pub storage: Storage,
    /// Bytes the whole site may hold (0 = no cap).
    pub cap: u64,
    /// What the token of a share link is put after.
    pub links: String,
}

type Answered = Result<Answer, Refuse>;
type Running = std::pin::Pin<Box<dyn Future<Output = Answered> + Send>>;

/// One address: what it says of itself, and the function that answers.
struct At {
    files: Arc<Files>,
    path: &'static str,
    who: Who,
    method: Method,
    takes: Takes,
    leaves: bool,
    run: fn(Arc<Files>, Request) -> Running,
}

#[async_trait]
impl Address for At {
    fn path(&self) -> &'static str {
        self.path
    }
    fn who(&self) -> Who {
        self.who
    }
    fn method(&self) -> Method {
        self.method
    }
    fn takes(&self) -> Takes {
        self.takes
    }
    fn leaves_site(&self) -> bool {
        self.leaves
    }
    async fn answer(&self, req: Request) -> Answered {
        (self.run)(self.files.clone(), req).await
    }
}

/// `(method, path, who, takes, leaves, function)`, one line for each address.
macro_rules! addresses {
    ($m:ident, $files:ident: $($method:ident $path:literal $who:expr, $takes:expr, $leaves:literal => $run:path;)*) => {
        $($m.address(At {
            files: $files.clone(),
            path: $path,
            who: $who,
            method: Method::$method,
            takes: $takes,
            leaves: $leaves,
            run: |files, req| Box::pin($run(files, req)),
        });)*
    };
}
use addresses;

impl Module for Files {
    fn manifest(&self) -> &'static str {
        include_str!("../module.toml")
    }

    fn register(&self, m: &mut ModuleBuilder) {
        let files = Arc::new(Files {
            storage: self.storage.clone(),
            cap: self.cap,
            links: self.links.clone(),
        });
        // As a visitor, not as `Who::Anyone`: what is not there asks no old
        // address and is no page.
        addresses!(m, files:
            Get "/media/{id}" Who::Visitor("storage:media"), Takes::Nothing, true => media;
            Get "/s/{token}" Who::Visitor("storage:link"), Takes::Nothing, true => link;
        );
        person::register(m, &files);
        own::register(m, &files);
    }
}

fn refused(e: StorageError) -> Refuse {
    let FilesRefused { status, code, text } = e.into();
    Refuse::Said { status, code, text }
}

/// Why a file cannot be, or be asked for, of the subject that was named.
fn not_of(e: SubjectRefused) -> Refuse {
    Refuse::Command(match e {
        SubjectRefused::NotTheirs => CommandError::Forbidden {
            reason: "not their subject".to_owned(),
        },
        SubjectRefused::Invalid => {
            let mut errors = FieldErrors::default();
            let (at, why) = ("/subject_id".to_owned(), "invalid subject".to_owned());
            errors.insert(at, "storage.invalid".to_owned(), why);
            CommandError::Invalid(errors)
        }
    })
}

/// The query's `name`, read as `T`.
fn asked<T: FromStr>(req: &Request, name: &str) -> Result<Option<T>, Refuse> {
    let read = |v: &String| {
        v.parse().map_err(|_| Refuse::Said {
            status: 400,
            code: "storage.invalid",
            text: format!("{name} is not what it takes"),
        })
    };
    req.query.get(name).map(read).transpose()
}

/// The person who asks. What they may do at all the address says; this is
/// whose files they see.
fn person_of(req: &Request) -> Caller {
    let ctx = req.asked().clone();
    let sees = Sees {
        site_only: !ctx.actor.can("storage:members"),
        every_chat: ctx.actor.can("data:read"),
    };
    Caller::person(ctx, sees)
}

/// The customer who asks.
fn customer_of(req: &Request) -> Result<Caller, Refuse> {
    let subject = req.member();
    let subject = subject.ok_or_else(|| Refuse::Failed("a customer with no name".to_owned()))?;
    let ctx = req.asked().clone();
    Ok(Caller::end_user(ctx, subject.to_owned(), MEMBER_LIMITS))
}

/// How long it may be kept where a picture is. Less than the address it leads
/// to holds.
const PICTURE_SECONDS: u32 = 300;

/// `GET /media/{id}?w=640`: site media, led to the closest variant (WebP, or
/// JPEG for photos; see `karb_media`), default 1280 wide.
async fn media(files: Arc<Files>, req: Request) -> Answered {
    let width = asked(&req, "w")?.unwrap_or(1280).min(4096);
    let url = files.storage.media_url(req.param("id"), width, req.now());
    Ok(Answer::Leave {
        to: url.await.map_err(refused)?.url,
        keep: Some(PICTURE_SECONDS),
    })
}

/// `GET /s/{token}`: a share link. It spends one download, then leads to an
/// address that holds for some minutes.
async fn link(files: Arc<Files>, req: Request) -> Answered {
    let spent = files.storage.redeem_share(req.asked(), req.param("token"));
    let (_, url) = spent.await.map_err(refused)?;
    Ok(Answer::Leave {
        to: url.url,
        keep: None,
    })
}
