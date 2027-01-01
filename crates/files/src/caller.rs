//! Who asks for files, and which of them they may see: a site user (any
//! subject), or an end user (their own). The rights themselves are asked by
//! whoever serves the address.

use crate::{CHAT_SUBJECT, FileView, Kind, SITE_SUBJECT, Scope, Storage, StorageError};
use crate::{delete_if_there, valid_subject};
use karb_core::end_user;
use karb_core::sdk::Ctx;

/// What a signed-in member gets instead of the whole end-user surface.
#[derive(Debug, Clone, Copy)]
pub struct MemberLimits {
    /// Their quota, unless one is set for the subject.
    pub quota_bytes: u64,
    /// Live files each may keep, unfinished uploads included.
    pub max_files: u64,
    /// Uploads each may attempt in an hour (in memory, per process).
    pub uploads_per_hour: usize,
}

/// What every customer of a site gets.
pub const MEMBER_LIMITS: MemberLimits = MemberLimits {
    quota_bytes: 104_857_600,
    max_files: 1000,
    uploads_per_hour: 120,
};

pub struct Caller {
    pub ctx: Ctx,
    /// `Some` for an end user: every call is scoped to this subject, and
    /// within these limits. There is no end user without.
    own: Option<(String, MemberLimits)>,
    sees: Sees,
}

/// What a dashboard user sees beside the site's files and their own chat's.
/// Named, so that the two can't be given in the wrong order.
#[derive(Debug, Clone, Copy, Default)]
pub struct Sees {
    /// Without `storage:members`: never another subject's files.
    pub site_only: bool,
    /// With `data:read`: every chat, and so every chat's files.
    pub every_chat: bool,
}

/// Why a new file cannot belong to the subject asked for.
#[derive(Debug, PartialEq, Eq)]
pub enum SubjectRefused {
    NotTheirs,
    Invalid,
}

/// Why a small file was not kept.
#[derive(Debug)]
pub enum KeepError {
    /// The member keeps as many files as they may: this many.
    TooMany(u64),
    /// The member's account was erased while the bytes were in flight.
    Nobody,
    Store(StorageError),
    Failed(anyhow::Error),
}

impl Caller {
    pub fn person(ctx: Ctx, sees: Sees) -> Caller {
        Caller {
            ctx,
            own: None,
            sees,
        }
    }

    pub fn end_user(ctx: Ctx, subject: String, limits: MemberLimits) -> Caller {
        Caller {
            ctx,
            own: Some((subject, limits)),
            sees: Sees::default(),
        }
    }

    /// The limits of an end user; a person has none here.
    pub fn limits(&self) -> Option<MemberLimits> {
        self.own.as_ref().map(|(_, limits)| *limits)
    }

    pub fn scope(&self) -> Scope<'_> {
        match &self.own {
            Some((s, _)) => Scope::Subject(s),
            None if self.sees.site_only => Scope::Subject(SITE_SUBJECT),
            None => Scope::All,
        }
    }

    /// Whether this caller sees the files of `subject`. A chat's files are
    /// its person's, and theirs who may read every chat.
    fn sees(&self, subject: &str) -> bool {
        if let Some((own, _)) = &self.own {
            return own == subject;
        }
        match subject.strip_prefix(CHAT_SUBJECT) {
            Some(person) => self.sees.every_chat || person == self.ctx.actor.sub,
            None => !self.sees.site_only || subject == SITE_SUBJECT,
        }
    }

    /// The subject to look for file `id` under: its own when this caller
    /// sees it, else the file is not there.
    pub async fn subject_of(&self, storage: &Storage, id: &str) -> Result<String, StorageError> {
        if let Some((own, _)) = &self.own {
            return Ok(own.clone());
        }
        let file = storage.get(id, Scope::All).await?;
        if self.sees(&file.subject_id) {
            Ok(file.subject_id)
        } else {
            Err(StorageError::NotFound)
        }
    }

    /// The subject a new file belongs to: an end user's own, else the
    /// requested one (default `site`). `chat` is the caller's own chat.
    pub fn subject_for(&self, requested: Option<&str>) -> Result<String, SubjectRefused> {
        match (&self.own, requested) {
            (Some((own, _)), _) => Ok(own.clone()),
            (None, Some("chat")) => Ok(format!("{CHAT_SUBJECT}{}", self.ctx.actor.sub)),
            (None, Some(s)) if !self.sees(s) => Err(SubjectRefused::NotTheirs),
            (None, Some(s)) if valid_subject(s) => Ok(s.to_owned()),
            (None, Some(_)) => Err(SubjectRefused::Invalid),
            (None, None) => Ok(SITE_SUBJECT.to_owned()),
        }
    }

    /// A page of the files this caller sees, newest first, and where the next
    /// one starts.
    pub async fn list(
        &self,
        storage: &Storage,
        subject: Option<&str>,
        mut kind: Option<Kind>,
        before: Option<String>,
        limit: Option<u32>,
    ) -> Result<(Vec<FileView>, Option<String>), StorageError> {
        if self.own.is_some() {
            if kind == Some(Kind::Media) {
                return Err(StorageError::Forbidden);
            }
            kind = Some(Kind::File);
        }
        let scope = match (&self.own, subject) {
            (Some(_), _) => self.scope(),
            (None, Some(s)) if !self.sees(s) => return Err(StorageError::Forbidden),
            (None, Some(s)) => Scope::Subject(s),
            (None, None) => self.scope(),
        };
        let limit = limit.unwrap_or(50).clamp(1, 200);
        // Pages are read until enough files this caller sees are found.
        let mut items: Vec<FileView> = Vec::new();
        let mut before = before;
        loop {
            let page = storage
                .list(scope, kind, before.as_deref(), limit + 1)
                .await?;
            let full = page.len() as u32 == limit + 1;
            before = page.last().map(|f| f.id.clone());
            items.extend(page.into_iter().filter(|f| self.sees(&f.subject_id)));
            if !full || items.len() as u32 > limit {
                break;
            }
        }
        let next = (items.len() as u32 > limit).then(|| {
            items.truncate(limit as usize);
            items.last().map(|f| f.id.clone())
        });
        Ok((items, next.flatten()))
    }

    /// Stores a small file, within a member's number of files. `storage` is
    /// the store under this caller's quota.
    pub async fn keep_small(
        &self,
        storage: &Storage,
        subject: &str,
        kind: Kind,
        filename: &str,
        content_type: &str,
        bytes: Vec<u8>,
    ) -> Result<FileView, KeepError> {
        if let Some((_, l)) = &self.own {
            let kept = storage.count_of(subject).await;
            let kept = kept.map_err(|e| KeepError::Failed(e.into()))?;
            if kept >= l.max_files {
                return Err(KeepError::TooMany(l.max_files));
            }
        }
        let f = storage
            .put_small(&self.ctx, subject, kind, filename, content_type, bytes)
            .await
            .map_err(KeepError::Store)?;
        // A member's account may have been erased while the bytes were in
        // flight: nothing is kept for nobody.
        if self.own.is_some() {
            let account = end_user::get(&storage.pool, subject, self.ctx.clock.now())
                .await
                .map_err(KeepError::Failed)?;
            if account.is_none() {
                delete_if_there(storage, &self.ctx, &f.id, self.scope())
                    .await
                    .map_err(KeepError::Store)?;
                return Err(KeepError::Nobody);
            }
        }
        Ok(f)
    }
}
