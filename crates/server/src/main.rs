//! The `karb` binary: one site per process, everything from `--config`.

use anyhow::{Context, bail};
use clap::{Parser, Subcommand};
use karb_core::{auth, config::Config, db, eventlog};
use std::io::BufRead;
use std::path::{Path, PathBuf};

#[derive(Parser)]
#[command(
    name = "karb",
    version = env!("KARB_VERSION"),
    about = "A Persian-first CMS in one binary"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Internal: read one uploaded document from the pipe, as the child
    /// process of a running site (see `karb_docs::sandbox`).
    #[command(name = karb_docs::sandbox::CHILD_COMMAND, hide = true)]
    ReadDocument,
    /// Run the site: public pages, the dashboard at /admin and the API at /v1.
    Serve {
        #[arg(long)]
        config: PathBuf,
    },
    /// Create the database if needed and apply pending migrations.
    Migrate {
        #[arg(long)]
        config: PathBuf,
    },
    /// Inspect the event log.
    Audit {
        #[command(subcommand)]
        command: AuditCommand,
    },
    /// Probe the running server's /healthz on the configured port; exits 1 if unhealthy.
    /// Meant for container health checks (the image has no shell or curl).
    Health {
        #[arg(long)]
        config: PathBuf,
        /// Probe `/readyz` (loopback only: the site can do its job) instead of `/healthz`.
        #[arg(long)]
        ready: bool,
    },
    /// Report the site's state from its database (read-only): migrations,
    /// heartbeat, audit chain, outbox, providers, backup age. Exits 0
    /// healthy, 1 degraded, 2 critical.
    Status {
        #[arg(long)]
        config: PathBuf,
        /// The backup directory, to report the newest backup's age.
        #[arg(long)]
        backup_dir: Option<PathBuf>,
    },
    /// Manage users.
    User {
        #[command(subcommand)]
        command: UserCommand,
    },
    /// Copy the database to `<dir>/karb-<UTC time>.db` (safe while the
    /// site runs), then delete this command's backups older than
    /// `--keep-days`. Prints the new file's path.
    Backup {
        #[arg(long)]
        config: PathBuf,
        #[arg(long)]
        dir: PathBuf,
        #[arg(long, default_value_t = 30)]
        keep_days: u32,
    },
    /// Seed the site from a starter pack.
    Pack {
        #[command(subcommand)]
        command: PackCommand,
    },
    /// The site's pages.
    Pages {
        #[command(subcommand)]
        command: PagesCommand,
    },
    /// The site's prepaid wallet.
    Wallet {
        #[command(subcommand)]
        command: WalletCommand,
    },
    /// What this site is entitled to (the operator's).
    Entitlement {
        #[command(subcommand)]
        command: EntitlementCommand,
    },
    /// The operator's raw data tools (never exposed over HTTP).
    Data {
        #[command(subcommand)]
        command: DataCommand,
    },
    /// Translations of the site's pages and chrome.
    Translations {
        #[command(subcommand)]
        command: TranslationsCommand,
    },
    /// The contract a shell is built against: commands, records, views.
    Contract {
        #[command(subcommand)]
        command: ContractCommand,
    },
    /// The site's home: its definition as files (see the home design spec).
    Home {
        #[command(subcommand)]
        command: HomeCommand,
    },
}

#[derive(Subcommand)]
enum ContractCommand {
    /// Write this build's contract as JSON, from a fresh empty site: the
    /// same for every site on this build. Needs no config.
    Export {
        /// Write to this file; standard output when left out.
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Compare this build's contract with an older export. Prints what a
    /// client built for the older one would lose; exits 1 if anything.
    Check {
        #[arg(long)]
        against: PathBuf,
    },
}

#[derive(Subcommand)]
enum HomeCommand {
    /// Write the site's definition into `--dir` as text files made to be
    /// kept in git: published pages, posts, catalogue and set-up records,
    /// the site's public settings, published translations and which modules
    /// are on. No personal data, no draft, no inactive row, no secret, no
    /// timestamp; the rows of a switched-off module are kept, so switching
    /// it on again loses nothing. Prints `+`, `~` or `-` and a path per
    /// file it adds, changes or removes; prints nothing, and writes nothing,
    /// when the directory already matches. Only the files it owns are
    /// touched: `.git` and anything else in the directory stay. Links in
    /// menus and ids inside page documents are not checked yet.
    /// `MANIFEST.json`, written last, lists every file with its SHA-256.
    Export {
        #[arg(long)]
        config: PathBuf,
        #[arg(long)]
        dir: PathBuf,
        /// Say what would change and write no file. The site is still opened
        /// the normal way, so a newer binary migrates its database.
        #[arg(long)]
        dry_run: bool,
    },
}

#[derive(Subcommand)]
enum TranslationsCommand {
    /// Load translations from a JSON file (see docs/guides/translations-file.md).
    /// Checks the whole file first; running it again changes nothing.
    Import {
        #[arg(long)]
        config: PathBuf,
        #[arg(long)]
        file: PathBuf,
        /// Say what would change, write nothing.
        #[arg(long)]
        dry_run: bool,
    },
    /// Print a ready-to-fill import file: every field still to translate, with
    /// its base text, for one language.
    Missing {
        #[arg(long)]
        config: PathBuf,
        #[arg(long)]
        /// `fa`, `ar` or `en`.
        lang: String,
    },
}

#[derive(Subcommand)]
enum DataCommand {
    /// Emergency edit of one row: takes a backup into `--backup-dir`
    /// first, then sets the columns and records a `data.put` event (column
    /// names only, never values). Prints the backup's path.
    Put {
        #[arg(long)]
        config: PathBuf,
        #[arg(long)]
        table: String,
        /// The row's key as Daftar shows it (`id`, `rowid`, or a JSON array).
        #[arg(long)]
        key: String,
        /// `column=value`, repeatable. Values are text; SQLite's column
        /// affinity converts numbers.
        #[arg(long = "set", value_name = "COLUMN=VALUE", required = true)]
        sets: Vec<String>,
        /// Where the backup taken before the write goes.
        #[arg(long)]
        backup_dir: PathBuf,
    },
    /// Load bulk data through a module's `<module>.import` command: each
    /// line of `--input` (JSONL) is one command input, run in order. Stops
    /// at the first bad line; lines before it stay.
    Import {
        #[arg(long)]
        config: PathBuf,
        /// The command, e.g. `licenses.import`. Only names ending `.import`.
        #[arg(long)]
        command: String,
        #[arg(long)]
        input: PathBuf,
    },
}

#[derive(Subcommand)]
enum WalletCommand {
    /// Print the balance, open holds and spending per capability.
    Show {
        #[arg(long)]
        config: PathBuf,
    },
    /// Add credit in rials, as the operator. Idempotent on `--ref`: the same
    /// reference never credits twice. The first top-up ends free mode.
    Topup {
        #[arg(long)]
        config: PathBuf,
        /// Amount in rials (not toman).
        rial: i64,
        /// A unique reference, e.g. the bank transfer's tracking number.
        #[arg(long = "ref")]
        reference: String,
    },
    /// The operator's price list (never editable from the dashboard).
    Prices {
        #[command(subcommand)]
        command: PricesCommand,
    },
}

#[derive(Subcommand)]
enum EntitlementCommand {
    /// Give the site a feature without a charge. A running server applies it
    /// at its next start or daily check.
    Grant {
        #[arg(long)]
        config: PathBuf,
        /// A feature key, e.g. `module:shop`.
        #[arg(long)]
        feature: String,
        /// RFC 3339; left out: no end.
        #[arg(long)]
        until: Option<String>,
        #[arg(long, default_value = "")]
        note: String,
    },
}

#[derive(Subcommand)]
enum PricesCommand {
    /// Print the effective price list as TOML and where it comes from.
    Show {
        #[arg(long)]
        config: PathBuf,
    },
    /// Store a price list from a TOML file (the shape of `[wallet.prices]`).
    /// A `[wallet.prices]` table in the config file still takes precedence.
    Set {
        #[arg(long)]
        config: PathBuf,
        #[arg(long)]
        file: PathBuf,
        /// For a module that is off on this site and priced for the first
        /// time: give it to this site, or sell it to it. Required then.
        #[arg(long)]
        off_modules: Option<OffModules>,
    },
}

#[derive(Clone, Copy, PartialEq, clap::ValueEnum)]
enum OffModules {
    Grant,
    Sell,
}

#[derive(Subcommand)]
enum PagesCommand {
    /// Unwrap every layout container on every page, deepest first, so the
    /// blocks stand in their sections in order (the back-out of UI
    /// primitives stage 5b; run it before going back to an older binary).
    /// Prints `page <slug>: unwrapped <n>` per page it changes.
    Flatten {
        #[arg(long)]
        config: PathBuf,
        /// Report what would change, write nothing.
        #[arg(long)]
        dry_run: bool,
        /// Unwrap only containers of this type, such as `rail`.
        #[arg(long = "type", value_name = "TYPE")]
        only: Option<String>,
    },
    /// Turn every piece placed on every page into the page's own blocks
    /// (the back-out of UI primitives stage 5c; run it before going back to
    /// an older binary). Prints `page <slug>: detached <n>` per page, with
    /// the number of repeats over a source when there are any.
    DetachAll {
        #[arg(long)]
        config: PathBuf,
        /// Report what would change, write nothing.
        #[arg(long)]
        dry_run: bool,
    },
    /// Put every twin (version 2 of a built-in block) on every page back to
    /// its template, so the page is stored as before its owner converted it
    /// (the back-out of UI primitives stage 5d; run it before going back to
    /// an older binary). Prints `page <slug>: untwinned <n>` per page.
    Untwin {
        #[arg(long)]
        config: PathBuf,
        /// Report what would change, write nothing.
        #[arg(long)]
        dry_run: bool,
    },
    /// Clear every motion step (`enter`, `hover`) on every page, keeping
    /// every other style key (the back-out of UI primitives stage 6a; run it
    /// before going back to an older binary). Prints `page <slug>: unmotion
    /// <n>` per page.
    Unmotion {
        #[arg(long)]
        config: PathBuf,
        /// Report what would change, write nothing.
        #[arg(long)]
        dry_run: bool,
    },
    /// Clear the named style keys (`--key span --key span_rows --key stay`)
    /// on every block of every page, keeping every other key (the back-out of
    /// the `place` keys; run it before going back to an older binary). Prints
    /// `page <slug>: cleared <n>` per page.
    Unstyle {
        #[arg(long)]
        config: PathBuf,
        /// A style key to clear; repeat for more.
        #[arg(long = "key", required = true)]
        keys: Vec<String>,
        /// Report what would change, write nothing.
        #[arg(long)]
        dry_run: bool,
    },
    /// Clear every text size and every palette surface (a tone or a blend)
    /// on every page, then the theme's palette and its own `2xl` type step,
    /// keeping every other key (the back-out of steps on a node, #670
    /// package 1; run it before going back to an older binary). Prints
    /// `page <slug>: cleared <n>` per page and `theme: palette cleared`.
    Unstep {
        #[arg(long)]
        config: PathBuf,
        /// Report what would change, write nothing.
        #[arg(long)]
        dry_run: bool,
    },
    /// Clear the full width (`width: full`) of every section on every page,
    /// keeping every other key (the back-out of UI primitives gap G1; run
    /// it before going back to an older binary). Prints `page <slug>:
    /// unfull <n>` per page.
    Unfull {
        #[arg(long)]
        config: PathBuf,
        /// Report what would change, write nothing.
        #[arg(long)]
        dry_run: bool,
    },
}

#[derive(Subcommand)]
enum PackCommand {
    /// Add the pack's theme, pages and posts the site lacks; never overwrites.
    /// Prints `+ page home` for an addition and `= page about` for a kept one.
    Apply {
        #[arg(long)]
        config: PathBuf,
        /// A built-in pack name (`professional`), or a directory holding a
        /// `pack.json` (a customer's own pack, e.g. `sites/<domain>`).
        #[arg(long, value_name = "NAME|DIR", required_unless_present = "recipe")]
        pack: Option<String>,
        /// A recipe: one JSON file that names the pack, its look and the
        /// business (docs/guides/site-recipe.md), in place of `--pack`,
        /// `--vars` and `--direction`.
        #[arg(long, value_name = "FILE", conflicts_with_all = ["pack", "vars", "direction", "demo"])]
        recipe: Option<PathBuf>,
        /// Report what would change without writing anything; with
        /// `--vars`, also the filled text of the pages and posts it would add.
        #[arg(long)]
        dry_run: bool,
        /// A file of `key=value` lines that fill the pack's `{{key}}`
        /// placeholders (as data, in one pass): `business_name`, `city`,
        /// `phone`, `mobile`, `address`, `map_link`, `instagram`, `hours`,
        /// `tagline`.
        #[arg(long, value_name = "FILE")]
        vars: Option<PathBuf>,
        /// One of the pack's looks, by id (`karb pack directions` lists
        /// them); without it the pack is applied as written.
        #[arg(long, value_name = "ID")]
        direction: Option<String>,
        /// Also add the pack's sample people (`demo.json`: enquiries,
        /// purchase requests, CRM rows). For a demo site only, never a
        /// customer's.
        #[arg(long)]
        demo: bool,
        /// The business's own main colour, `#RRGGBB`, on top of the pack or
        /// direction.
        #[arg(long, value_name = "#RRGGBB", conflicts_with = "recipe")]
        primary: Option<String>,
        /// The business's second colour, `#RRGGBB`.
        #[arg(long, value_name = "#RRGGBB", conflicts_with = "recipe")]
        accent: Option<String>,
        /// Close visitors' forms: the «نمونهٔ عمومی» setting, for a sample
        /// that strangers see. Never for a customer's demo or site.
        #[arg(long)]
        public_sample: bool,
        /// For a site export only: apply files that differ from its
        /// `MANIFEST.json` (a change made by hand or in git). A missing file
        /// is still refused.
        #[arg(long, conflicts_with = "recipe")]
        edited: bool,
    },
    /// A sample site stops being one: removes what `apply --demo` made and
    /// nobody has changed, then the sample marker. Safe to run again.
    /// Restart the server afterwards.
    DemoRemove {
        #[arg(long)]
        config: PathBuf,
        /// The pack that was applied with `--demo`; needed unless it is
        /// built into this binary.
        #[arg(long, value_name = "NAME|DIR")]
        pack: Option<String>,
        /// Print what would be removed and kept; write nothing.
        #[arg(long)]
        dry_run: bool,
        /// Take the sample marker away although made-up items stay.
        #[arg(long)]
        accept_kept: bool,
        /// Delete on a site with no sample marker, which is otherwise only
        /// listed. Check the list first.
        #[arg(long)]
        remove_unmarked: bool,
    },
    /// List the looks a pack can be applied in, `default` first: one
    /// `id<TAB>label<TAB>about` line each, or a JSON array with `--json`.
    /// Reads only the pack; no site is opened.
    Directions {
        /// A built-in pack name, or a directory holding a `pack.json`.
        #[arg(long, value_name = "NAME|DIR")]
        pack: String,
        #[arg(long)]
        json: bool,
    },
}

#[derive(Subcommand)]
enum AuditCommand {
    /// Recompute the hash chain; exits 1 if it was tampered with.
    Verify {
        #[arg(long)]
        config: PathBuf,
    },
}

#[derive(Subcommand)]
enum UserCommand {
    /// Reset a user's password (new one on stdin) and end all of their
    /// sessions: the recovery path for a lost or leaked password.
    SetPassword {
        #[arg(long)]
        config: PathBuf,
        #[arg(long)]
        username: String,
    },
    /// Add the site's owner (role `admin`) with no usable password. With
    /// `--phone` the owner signs in by a code sent to that phone (#192);
    /// with `--setup-link` a one-time setup token is printed on stdout, and
    /// nothing else: the owner sets a first password with it within 72
    /// hours (`/admin/setup`). At least one of the two is required.
    CreateOwner {
        username: String,
        #[arg(long)]
        config: PathBuf,
        /// Print a one-time setup token (#201).
        #[arg(long)]
        setup_link: bool,
        /// The owner's mobile, stored as verified: sign-in by code.
        #[arg(long)]
        phone: Option<String>,
    },
    /// Replace an owner's unused setup link with a new one (#355) and print
    /// its token on stdout, and nothing else. For an owner whose link SMS
    /// never arrived. Exits 3, printing nothing on stdout, when the user
    /// already set a password or never had a setup link.
    SetupLink {
        username: String,
        #[arg(long)]
        config: PathBuf,
    },
    /// Break-glass (#192): set a user's verified phone without a code, so
    /// they can sign in by code. Refuses a number another user has.
    SetPhone {
        username: String,
        phone: String,
        #[arg(long)]
        config: PathBuf,
    },
    /// Add a user. The password is read from stdin, never from arguments.
    Add {
        #[arg(long)]
        config: PathBuf,
        #[arg(long)]
        username: String,
        #[arg(long, default_value = "admin")]
        role: String,
    },
}

/// Exit code of `user setup-link` when the owner needs no link (already
/// signed in) or cannot have one; the job runner reads it.
const SETUP_LINK_REFUSED: i32 = 3;

/// How long an owner's setup link works (RFC §10.8).
const SETUP_LINK_TTL: std::time::Duration = std::time::Duration::from_secs(72 * 3600);

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    // Before the runtime and the logger: the reader starts no thread it does
    // not need, and the PDF parsers have nowhere to write document content.
    if matches!(cli.command, Command::ReadDocument) {
        karb_docs::sandbox::child();
        return Ok(());
    }
    run(cli)
}

#[tokio::main]
async fn run(cli: Cli) -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .with_writer(std::io::stderr)
        .init();

    match cli.command {
        Command::ReadDocument => unreachable!("handled before the runtime starts"),
        Command::Serve { config } => serve(load_site(&config)?).await,
        Command::Backup {
            config,
            dir,
            keep_days,
        } => {
            let config = Config::load(&config)?;
            let db_file = config.data_dir.join(db::DB_FILE);
            // Never create an empty database just to back it up.
            anyhow::ensure!(db_file.exists(), "no database at {}", db_file.display());
            let pool = db::open(&config.data_dir).await?;
            let now = chrono::Utc::now();
            let file = karb_core::backup::backup_into(&pool, &dir, now).await?;
            let removed = karb_core::backup::rotate(
                &dir,
                now - chrono::Duration::days(i64::from(keep_days)),
            )?;
            for old in &removed {
                eprintln!("removed {}", old.display());
            }
            println!("{}", file.display());
            Ok(())
        }
        Command::Migrate { config } => {
            let config = load_site(&config)?;
            let pool = db::open(&config.data_dir).await?;
            follow_country(&pool, &config).await?;
            eprintln!("migrations applied in {}", config.data_dir.display());
            Ok(())
        }
        Command::Audit {
            command: AuditCommand::Verify { config },
        } => {
            let config = load_site(&config)?;
            let pool = db::open(&config.data_dir).await?;
            let v = eventlog::verify(&pool).await?;
            match v.first_bad_seq {
                None => {
                    let (seq, hash) = v.head.unwrap_or_else(|| (0, eventlog::GENESIS.to_owned()));
                    println!("ok: {} events, head seq {seq} hash {hash}", v.rows);
                    Ok(())
                }
                Some(seq) => {
                    println!("chain broken at seq {seq}");
                    std::process::exit(1);
                }
            }
        }
        Command::Health { config, ready } => {
            let config = Config::load(&config)?;
            let path = if ready { "/readyz" } else { "/healthz" };
            match karb_server::health::probe(config.bind, path, std::time::Duration::from_secs(3)) {
                Ok(()) => {
                    println!("ok");
                    Ok(())
                }
                Err(err) => {
                    println!("{err}");
                    std::process::exit(1);
                }
            }
        }
        Command::Status { config, backup_dir } => {
            let config = Config::load(&config)?;
            let report =
                karb_server::status::report(&config, backup_dir.as_deref(), chrono::Utc::now())
                    .await;
            println!("{report}");
            std::process::exit(report.level().exit_code());
        }
        Command::User {
            command:
                UserCommand::Add {
                    config,
                    username,
                    role,
                },
        } => {
            let config = load_site(&config)?;
            let password = read_password()?;
            let pool = db::open(&config.data_dir).await?;
            follow_country(&pool, &config).await?;
            let user = auth::create_user(&pool, &username, &password, &role).await?;
            eprintln!("created user {} ({})", user.username, user.sub);
            Ok(())
        }
        Command::User {
            command:
                UserCommand::CreateOwner {
                    username,
                    config,
                    setup_link,
                    phone,
                },
        } => {
            anyhow::ensure!(
                setup_link || phone.is_some(),
                "create-owner needs --phone or --setup-link"
            );
            let config = load_site(&config)?;
            let phone = phone
                .map(|p| {
                    karb_core::types::phone::local_mobile(&p, config.country).ok_or_else(|| {
                        anyhow::anyhow!("--phone is not a mobile number this site accepts")
                    })
                })
                .transpose()?;
            let pool = db::open(&config.data_dir).await?;
            follow_country(&pool, &config).await?;
            // An owner is made whole or not at all: a phone someone already
            // has is refused before the user exists.
            if let Some(phone) = &phone {
                let taken: Option<i64> = sqlx::query_scalar("SELECT 1 FROM users WHERE phone = ?")
                    .bind(phone)
                    .fetch_optional(&pool)
                    .await?;
                anyhow::ensure!(taken.is_none(), "another user has this phone");
            }
            // A random password nobody sees; the setup link replaces it.
            let unusable: String = rand::random::<[u8; 32]>()
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect();
            let user = auth::create_user(&pool, &username, &unusable, "admin").await?;
            if let Some(phone) = &phone {
                karb_core::phone_signin::set_phone(&pool, &user.username, phone).await?;
                eprintln!("created owner {}; signs in by phone code", user.username);
            }
            if setup_link {
                let token = auth::issue_setup_link(&pool, &user.sub, SETUP_LINK_TTL).await?;
                eprintln!(
                    "created owner {} with a setup link (72 hours)",
                    user.username
                );
                println!("{token}");
            }
            Ok(())
        }
        Command::User {
            command: UserCommand::SetupLink { username, config },
        } => {
            use karb_core::auth::ReissueError;
            let config = Config::load(&config)?;
            let pool = db::open(&config.data_dir).await?;
            match auth::reissue_setup_link(&pool, &username, SETUP_LINK_TTL).await {
                Ok(token) => {
                    eprintln!("new setup link issued (72 hours); the old one no longer works");
                    println!("{token}");
                    Ok(())
                }
                Err(
                    e @ (ReissueError::Active | ReissueError::NoLink | ReissueError::SwitchedOff),
                ) => {
                    eprintln!("no link issued: {e}");
                    std::process::exit(SETUP_LINK_REFUSED);
                }
                Err(e) => Err(e.into()),
            }
        }
        Command::User {
            command:
                UserCommand::SetPhone {
                    username,
                    phone,
                    config,
                },
        } => {
            let config = load_site(&config)?;
            let db_file = config.data_dir.join(db::DB_FILE);
            anyhow::ensure!(db_file.exists(), "no database at {}", db_file.display());
            let pool = db::open(&config.data_dir).await?;
            follow_country(&pool, &config).await?;
            karb_core::phone_signin::set_phone(&pool, &username, &phone).await?;
            eprintln!("phone set for {username}; they can sign in by code");
            Ok(())
        }
        Command::User {
            command: UserCommand::SetPassword { config, username },
        } => {
            let config = load_site(&config)?;
            let password = read_password()?;
            let db_file = config.data_dir.join(db::DB_FILE);
            anyhow::ensure!(db_file.exists(), "no database at {}", db_file.display());
            let pool = db::open(&config.data_dir).await?;
            let ended = auth::set_password(&pool, &username, &password).await?;
            eprintln!("password set for {username}; {ended} session(s) ended");
            Ok(())
        }
        Command::Pack {
            command:
                PackCommand::Apply {
                    config,
                    pack,
                    dry_run,
                    vars,
                    direction,
                    recipe,
                    demo,
                    primary,
                    accent,
                    public_sample,
                    edited,
                },
        } => {
            if let Some(recipe) = recipe {
                let config = load_site(&config)?;
                return karb_server::recipe::apply_cli(
                    config,
                    &recipe,
                    dry_run,
                    demo,
                    public_sample,
                )
                .await;
            }
            pack_apply(
                load_site(&config)?,
                &pack.context("--pack or --recipe is needed")?,
                vars.as_deref(),
                direction.as_deref(),
                dry_run,
                demo,
                karb_server::recipe::RecipeTheme {
                    primary,
                    accent,
                    ..Default::default()
                },
                public_sample,
                edited,
            )
            .await
        }
        Command::Pack {
            command:
                PackCommand::DemoRemove {
                    config,
                    pack,
                    dry_run,
                    accept_kept,
                    remove_unmarked,
                },
        } => {
            let opts = karb_server::pack_demo_remove::Options {
                dry_run,
                accept_kept,
                remove_unmarked,
            };
            pack_demo_remove(load_site(&config)?, pack.as_deref(), opts).await
        }
        Command::Pack {
            command: PackCommand::Directions { pack, json },
        } => pack_directions(&pack, json),
        Command::Pages {
            command:
                PagesCommand::Flatten {
                    config,
                    dry_run,
                    only,
                },
        } => pages_flatten(load_site(&config)?, dry_run, "flatten", only.as_deref()).await,
        Command::Pages {
            command: PagesCommand::DetachAll { config, dry_run },
        } => pages_flatten(load_site(&config)?, dry_run, "detach-all", None).await,
        Command::Pages {
            command: PagesCommand::Untwin { config, dry_run },
        } => pages_flatten(load_site(&config)?, dry_run, "untwin", None).await,
        Command::Pages {
            command: PagesCommand::Unmotion { config, dry_run },
        } => pages_flatten(load_site(&config)?, dry_run, "unmotion", None).await,
        Command::Home {
            command:
                HomeCommand::Export {
                    config,
                    dir,
                    dry_run,
                },
        } => home_export(load_site(&config)?, &dir, dry_run).await,
        Command::Pages {
            command: PagesCommand::Unfull { config, dry_run },
        } => pages_flatten(load_site(&config)?, dry_run, "unfull", None).await,
        Command::Pages {
            command:
                PagesCommand::Unstyle {
                    config,
                    keys,
                    dry_run,
                },
        } => {
            pages_flatten(
                load_site(&config)?,
                dry_run,
                "unstyle",
                Some(&keys.join(",")),
            )
            .await
        }
        Command::Pages {
            command: PagesCommand::Unstep { config, dry_run },
        } => pages_flatten(load_site(&config)?, dry_run, "unstep", None).await,
        Command::Wallet { command } => wallet_command(command).await,
        Command::Entitlement {
            command:
                EntitlementCommand::Grant {
                    config,
                    feature,
                    until,
                    note,
                },
        } => entitlement_grant(Config::load(&config)?, feature, until, note).await,
        Command::Data { command } => data_command(command).await,
        Command::Translations {
            command:
                TranslationsCommand::Import {
                    config,
                    file,
                    dry_run,
                },
        } => translations_import(config, &file, dry_run).await,
        Command::Translations {
            command: TranslationsCommand::Missing { config, lang },
        } => translations_missing(config, lang).await,
        Command::Contract {
            command: ContractCommand::Export { out },
        } => {
            let text = serde_json::to_string_pretty(&contract_now().await?)? + "\n";
            match out {
                Some(path) => std::fs::write(&path, text)
                    .with_context(|| format!("writing {}", path.display()))?,
                None => print!("{text}"),
            }
            Ok(())
        }
        Command::Contract {
            command: ContractCommand::Check { against },
        } => {
            let text = std::fs::read_to_string(&against)
                .with_context(|| format!("reading {}", against.display()))?;
            let old: serde_json::Value = serde_json::from_str(&text)
                .with_context(|| format!("{} is not JSON", against.display()))?;
            let lost = karb_server::contract::breaking(&old, &contract_now().await?);
            if lost.is_empty() {
                eprintln!("compatible: nothing in {} is lost", against.display());
                return Ok(());
            }
            for line in &lost {
                println!("{line}");
            }
            eprintln!("{} breaking change(s)", lost.len());
            std::process::exit(1);
        }
    }
}

/// The database's copy of the config's country and time zone, as a start would write them: a
/// host command may run before the first one since the config changed.
async fn follow_country(pool: &sqlx::SqlitePool, config: &Config) -> anyhow::Result<()> {
    karb_core::settings::store_country(pool, config.country, !config.sms.is_empty()).await?;
    karb_core::settings::store_zone(pool, config.tz()).await?;
    karb_server::app::report_currency(
        karb_core::settings::store_currency(pool, config.currency).await?,
    );
    Ok(())
}

/// The config of a site, with its brand read before anything else happens.
/// Backup, health and status name nothing and load the config alone, so a
/// brand folder that cannot be read never stops a backup.
fn load_site(path: impl AsRef<std::path::Path>) -> anyhow::Result<Config> {
    let config = Config::load(path.as_ref())?;
    karb_server::brand::install_for(&config)?;
    Ok(config)
}

/// `karb translations missing`: read-only, no command is run.
async fn translations_missing(config: PathBuf, lang: String) -> anyhow::Result<()> {
    let lang: karb_core::text::Lang = serde_json::from_value(serde_json::Value::String(lang))
        .context("the language is `fa`, `ar` or `en`")?;
    let config = load_site(&config)?;
    let db_file = config.data_dir.join(db::DB_FILE);
    anyhow::ensure!(db_file.exists(), "no database at {}", db_file.display());
    let caps = karb_server::app::capabilities(&config)?;
    let mut modules: Vec<Box<dyn karb_core::module::Module>> =
        vec![Box::new(karb_core::site::SiteModule)];
    modules.extend(karb_modules::all());
    let state = karb_server::app::build_state(config, modules, caps).await?;
    let rows = karb_server::translations_view::missing(&state, lang).await?;
    println!("{}", serde_json::to_string_pretty(&rows)?);
    Ok(())
}

/// This build's contract, read from a fresh site in a temporary folder
/// (every module, no provider), which is removed afterwards.
async fn contract_now() -> anyhow::Result<serde_json::Value> {
    // Always a new folder with a random name, removed when `dir` is dropped.
    let dir = tempfile::Builder::new()
        .prefix("karb-contract-")
        .tempdir()?;
    async {
        let mut modules: Vec<Box<dyn karb_core::module::Module>> =
            vec![Box::new(karb_core::site::SiteModule)];
        modules.extend(karb_modules::all());
        let caps = karb_server::app::capabilities(&Config::minimal(dir.path()))?;
        let state =
            karb_server::app::build_state(Config::minimal(dir.path()), modules, caps).await?;
        let doc = karb_server::contract::export(&state);
        state.pool.close().await;
        state.read_pool.close().await;
        anyhow::Ok(doc)
    }
    .await
}

/// `karb translations import`: as the operator, holding only
/// `translation:write`, through the command registry.
async fn translations_import(
    config: PathBuf,
    file: &std::path::Path,
    dry_run: bool,
) -> anyhow::Result<()> {
    let text =
        std::fs::read_to_string(file).with_context(|| format!("reading {}", file.display()))?;
    let config = load_site(&config)?;
    let db_file = config.data_dir.join(db::DB_FILE);
    anyhow::ensure!(db_file.exists(), "no database at {}", db_file.display());
    let caps = karb_server::app::capabilities(&config)?;
    let mut modules: Vec<Box<dyn karb_core::module::Module>> =
        vec![Box::new(karb_core::site::SiteModule)];
    modules.extend(karb_modules::all());
    let state = karb_server::app::build_state(config, modules, caps).await?;
    let operator = auth::Actor {
        sub: "operator:cli".to_owned(),
        username: "operator".to_owned(),
        perms: vec!["translation:write".to_owned()],
        kind: auth::ActorKind::Human,
    };
    let ctx = karb_core::ctx::Ctx::system(operator);
    let r = karb_server::translations_import::run(&state, &ctx, &text, dry_run).await?;
    let verb = if dry_run { "would change" } else { "changed" };
    println!("{} {verb}, {} unchanged", r.changed, r.unchanged);
    Ok(())
}

async fn data_command(command: DataCommand) -> anyhow::Result<()> {
    let (config, table, key, sets, backup_dir) = match command {
        DataCommand::Put {
            config,
            table,
            key,
            sets,
            backup_dir,
        } => (config, table, key, sets, backup_dir),
        DataCommand::Import {
            config,
            command,
            input,
        } => return data_import(config, &command, &input).await,
    };
    let sets = sets
        .iter()
        .map(|s| {
            s.split_once('=')
                .map(|(c, v)| (c.trim().to_owned(), v.to_owned()))
                .filter(|(c, _)| !c.is_empty())
                .with_context(|| format!("--set {s:?} is not column=value"))
        })
        .collect::<anyhow::Result<Vec<_>>>()?;
    let config = load_site(&config)?;
    let db_file = config.data_dir.join(db::DB_FILE);
    anyhow::ensure!(db_file.exists(), "no database at {}", db_file.display());
    let caps = karb_server::app::capabilities(&config)?;
    let mut modules: Vec<Box<dyn karb_core::module::Module>> =
        vec![Box::new(karb_core::site::SiteModule)];
    modules.extend(karb_modules::all());
    let state = karb_server::app::build_state(config, modules, caps).await?;
    // The backup comes first: no write happens without one.
    let file = karb_core::backup::backup_into(&state.pool, &backup_dir, chrono::Utc::now()).await?;
    println!("{}", file.display());
    let entities: Vec<_> = state
        .modules
        .list()
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|m| m["entities"].as_array().cloned().unwrap_or_default())
        .filter_map(|e| e["type"].as_str().and_then(|t| state.modules.entity(t)))
        .collect();
    let spec = karb_daftar::catalogue::table(&state.pool, &entities, &table)
        .await?
        .with_context(|| format!("no table {table}"))?;
    // The person at the server's console, never an agent.
    let operator = auth::Actor {
        sub: "operator:cli".to_owned(),
        username: "operator".to_owned(),
        perms: Vec::new(),
        kind: auth::ActorKind::Human,
    };
    let ctx = karb_core::ctx::Ctx::system(operator);
    let seq = karb_daftar::put::put(&state.pool, &ctx, &spec, &key, &sets)
        .await
        .map_err(|e| anyhow::anyhow!("{e}"))?;
    eprintln!(
        "{table} {key}: set {} column(s); event seq {seq}",
        sets.len()
    );
    Ok(())
}

/// `karb data import`: runs `command` once per JSONL line as the operator,
/// holding only `<module>:manage`. Through the command registry, so the
/// command's own checks and audit apply.
async fn data_import(
    config: PathBuf,
    command: &str,
    input: &std::path::Path,
) -> anyhow::Result<()> {
    use std::io::BufRead;
    let module = command
        .strip_suffix(".import")
        .filter(|m| !m.is_empty() && !m.contains('.'))
        .with_context(|| format!("{command:?} is not an import command (<module>.import)"))?;
    let file =
        std::fs::File::open(input).with_context(|| format!("opening {}", input.display()))?;
    let config = load_site(&config)?;
    let db_file = config.data_dir.join(db::DB_FILE);
    anyhow::ensure!(db_file.exists(), "no database at {}", db_file.display());
    let caps = karb_server::app::capabilities(&config)?;
    let mut modules: Vec<Box<dyn karb_core::module::Module>> =
        vec![Box::new(karb_core::site::SiteModule)];
    modules.extend(karb_modules::all());
    let state = karb_server::app::build_state(config, modules, caps).await?;
    let operator = auth::Actor {
        sub: "operator:cli".to_owned(),
        username: "operator".to_owned(),
        perms: vec![format!("{module}:manage")],
        // The operator on the server: may load a module not yet unlocked.
        kind: auth::ActorKind::System,
    };
    let ctx = karb_core::ctx::Ctx::system(operator);
    let (mut batches, mut bad) = (0usize, Vec::new());
    for (i, line) in std::io::BufReader::new(file).lines().enumerate() {
        let n = i + 1;
        let line = line.with_context(|| format!("line {n}: reading"))?;
        if line.trim().is_empty() {
            continue;
        }
        let value: serde_json::Value = match serde_json::from_str(&line) {
            Ok(value) => value,
            // The client loop's file is many lines of many businesses: one
            // bad line must not hold back the rest.
            Err(_) if command == "crm.import" => {
                bad.push(n);
                continue;
            }
            Err(e) => return Err(e).with_context(|| format!("line {n}: not JSON")),
        };
        let out = state
            .commands
            .run(&ctx, command, value)
            .await
            .map_err(|e| anyhow::anyhow!("line {n}: {e}"))?;
        // Counts and source ids: what the person running this needs to act on.
        if command == "crm.import" {
            println!("line {n}: {out}");
        }
        batches += 1;
    }
    println!("imported {batches} batches");
    anyhow::ensure!(bad.is_empty(), "not JSON, so not imported: lines {bad:?}");
    Ok(())
}

/// The modules `new` puts a first price on that are off on this site and were
/// never given to it, and those off at the upgrade that nobody has decided on.
async fn off_and_newly_priced(
    pool: &sqlx::SqlitePool,
    from_config: Option<&karb_core::wallet::PriceList>,
    new: &karb_core::wallet::PriceList,
) -> anyhow::Result<Vec<String>> {
    use karb_core::entitlement::{held_back, off_undecided};
    let (now, _) = karb_core::wallet::prices(pool, from_config).await?;
    let held = held_back(pool).await?;
    let priced = |list: &karb_core::wallet::PriceList, module: &str| {
        let name = format!("feature:module:{module}");
        list.units.iter().any(|u| u.capability == name)
    };
    let mut ask: std::collections::BTreeSet<String> = off_undecided(pool)
        .await?
        .into_iter()
        .filter(|m| priced(new, m) && !priced(&now, m))
        .collect();
    ask.extend(held.into_iter().filter(|m| priced(new, m)));
    Ok(ask.into_iter().collect())
}

/// `karb entitlement grant`: as the system actor, the only one that may,
/// through the command registry.
async fn entitlement_grant(
    config: Config,
    feature: String,
    until: Option<String>,
    note: String,
) -> anyhow::Result<()> {
    let caps = karb_server::app::capabilities(&config)?;
    let mut modules: Vec<Box<dyn karb_core::module::Module>> =
        vec![Box::new(karb_core::site::SiteModule)];
    modules.extend(karb_modules::all());
    let state = karb_server::app::build_state(config, modules, caps).await?;
    let ctx = karb_core::ctx::Ctx::system(auth::Actor::job(&[
        karb_core::entitlement::GRANT_PERMISSION,
    ]));
    let input = serde_json::json!({"feature": feature, "until": until, "note": note});
    let out = state
        .commands
        .run(&ctx, "entitlement.grant", input)
        .await
        .map_err(|e| anyhow::anyhow!("{e}"))?;
    println!("{out}");
    Ok(())
}

async fn wallet_command(command: WalletCommand) -> anyhow::Result<()> {
    use karb_core::wallet;
    let config = match &command {
        WalletCommand::Show { config }
        | WalletCommand::Topup { config, .. }
        | WalletCommand::Prices {
            command: PricesCommand::Show { config } | PricesCommand::Set { config, .. },
        } => config,
    };
    let config = load_site(config)?;
    let db_file = config.data_dir.join(db::DB_FILE);
    anyhow::ensure!(db_file.exists(), "no database at {}", db_file.display());
    let pool = db::open(&config.data_dir).await?;
    // The person at the server's console: a Human holding only the
    // operator's wallet permissions (agents can never reach this path).
    let operator = auth::Actor {
        sub: "operator:cli".to_owned(),
        username: "operator".to_owned(),
        perms: vec![
            wallet::TOPUP_PERMISSION.to_owned(),
            wallet::PRICES_PERMISSION.to_owned(),
        ],
        kind: auth::ActorKind::Human,
    };
    let ctx = karb_core::ctx::Ctx::system(operator);
    let from_config = config.wallet.as_ref().and_then(|w| w.prices.as_ref());
    if let WalletCommand::Prices { command } = &command {
        let mut modules: Vec<Box<dyn karb_core::module::Module>> =
            vec![Box::new(karb_core::site::SiteModule)];
        modules.extend(karb_modules::all());
        let sold = karb_core::module::module_features(&modules)?;
        if let PricesCommand::Set {
            file, off_modules, ..
        } = command
        {
            let text = std::fs::read_to_string(file)
                .with_context(|| format!("reading {}", file.display()))?;
            let prices: wallet::PriceList = toml::from_str(&text)
                .map_err(|e| anyhow::anyhow!("parsing {}: {}", file.display(), e.message()))?;
            // Refused here rather than at the site's next start.
            karb_core::entitlement::check_sold(&prices, &sold)?;
            let off = off_and_newly_priced(&pool, from_config, &prices).await?;
            if !off.is_empty() {
                let choice = off_modules.with_context(|| {
                    format!(
                        "off on this site and priced for the first time: {}. \
                         Add --off-modules grant (this site keeps them) or sell",
                        off.join(", ")
                    )
                })?;
                for module in &off {
                    if choice == OffModules::Grant {
                        let feature = format!("module:{module}");
                        let note = "off when first priced".to_owned();
                        entitlement_grant(config.clone(), feature, None, note).await?;
                    } else {
                        let now = karb_core::clock::to_db(chrono::Utc::now());
                        karb_core::entitlement::choose_to_sell(&pool, module, &now).await?;
                    }
                }
            }
            wallet::set_prices(&wallet::WalletCtx::new(&pool, &ctx), &prices)
                .await
                .map_err(|e| anyhow::anyhow!("{e}"))?;
            eprintln!("price list stored");
            if from_config.is_some() {
                eprintln!("note: [wallet.prices] in the config file overrides the stored list");
            }
        }
        let (prices, source) = wallet::prices(&pool, from_config).await?;
        println!(
            "# source: {}",
            serde_json::to_value(source)?.as_str().unwrap_or("")
        );
        for name in karb_core::entitlement::unsold(&prices, &sold) {
            println!("# ignored, this build has no such feature: {name:?}");
        }
        print!("{}", toml::to_string(&prices)?);
        return Ok(());
    }
    if let WalletCommand::Topup {
        rial, reference, ..
    } = &command
    {
        wallet::topup(&wallet::WalletCtx::new(&pool, &ctx), *rial, reference)
            .await
            .map_err(|e| anyhow::anyhow!("{e}"))?;
        eprintln!("topped up {rial} rial (ref {reference})");
    }
    let s = wallet::status(&pool).await?;
    println!("mode: {}", s.mode);
    println!("balance_rial: {}", s.balance_rial);
    println!("held_rial: {}", s.held_rial);
    println!("available_rial: {}", s.available_rial);
    for h in &s.holds {
        println!(
            "hold {} {} {} rial, expires {}",
            h.id, h.capability, h.amount_rial, h.expires_at
        );
    }
    for t in &s.totals {
        println!(
            "spent {} {} rial over {} use(s), quantity {}",
            t.capability, t.spent_rial, t.uses, t.quantity
        );
    }
    Ok(())
}

/// `karb home export`: the site's definition as files, into `dir`.
async fn home_export(config: Config, dir: &Path, dry_run: bool) -> anyhow::Result<()> {
    let db_file = config.data_dir.join(db::DB_FILE);
    anyhow::ensure!(db_file.exists(), "no database at {}", db_file.display());
    let caps = karb_server::app::capabilities(&config)?;
    let mut modules: Vec<Box<dyn karb_core::module::Module>> =
        vec![Box::new(karb_core::site::SiteModule)];
    modules.extend(karb_modules::all());
    let state = karb_server::app::build_state(config, modules, caps).await?;
    for change in karb_server::home::export(&state, dir, dry_run).await? {
        println!("{change}");
    }
    Ok(())
}

/// `karb pages flatten`: as the system actor, through `page.change`.
/// `pages flatten`, `detach-all`, `untwin`, `unmotion` or `unfull`, by `tool`.
async fn pages_flatten(
    config: Config,
    dry_run: bool,
    tool: &str,
    only: Option<&str>,
) -> anyhow::Result<()> {
    let db_file = config.data_dir.join(db::DB_FILE);
    anyhow::ensure!(db_file.exists(), "no database at {}", db_file.display());
    let caps = karb_server::app::capabilities(&config)?;
    let mut modules: Vec<Box<dyn karb_core::module::Module>> =
        vec![Box::new(karb_core::site::SiteModule)];
    modules.extend(karb_modules::all());
    let state = karb_server::app::build_state(config, modules, caps).await?;
    use karb_server::pages_cli;
    let lines: Vec<String> = match tool {
        "detach-all" => pages_cli::detach_all(&state, dry_run)
            .await?
            .iter()
            .map(ToString::to_string)
            .collect(),
        "untwin" => pages_cli::untwin(&state, dry_run)
            .await?
            .iter()
            .map(ToString::to_string)
            .collect(),
        "unmotion" => pages_cli::unmotion(&state, dry_run)
            .await?
            .iter()
            .map(ToString::to_string)
            .collect(),
        "unfull" => pages_cli::unfull(&state, dry_run)
            .await?
            .iter()
            .map(ToString::to_string)
            .collect(),
        "unstyle" => {
            let keys: Vec<String> = only
                .unwrap_or_default()
                .split(',')
                .map(str::to_owned)
                .collect();
            pages_cli::unstyle(&state, &keys, dry_run)
                .await?
                .iter()
                .map(ToString::to_string)
                .collect()
        }
        "unstep" => pages_cli::unstep(&state, dry_run)
            .await?
            .iter()
            .map(ToString::to_string)
            .collect(),
        _ => pages_cli::flatten(&state, dry_run, only)
            .await?
            .iter()
            .map(ToString::to_string)
            .collect(),
    };
    for line in lines {
        println!("{line}");
    }
    if dry_run {
        eprintln!("dry run: nothing written");
    }
    // A saved piece is never edited: the ones that still hold the keys keep this from being a clean way back.
    if tool == "unstyle" || tool == "unmotion" {
        // unmotion is the back-out of the two motion keys: the same check.
        let keys: Vec<String> = if tool == "unmotion" {
            vec!["enter".to_owned(), "hover".to_owned()]
        } else {
            only.unwrap_or_default()
                .split(',')
                .map(str::to_owned)
                .collect()
        };
        let held = karb_server::pages_cli::pieces_holding(&state, &keys).await?;
        if !held.is_empty() {
            let names: Vec<String> = held
                .iter()
                .map(|(piece, keys)| format!("{piece} ({})", keys.join(", ")))
                .collect();
            anyhow::bail!(
                "saved pieces still hold these keys: {}. A saved piece is not changed here. \
                 Replace it (a new version without the keys, its uses moved to it) or detach \
                 its uses, then remove the old version (composition.remove, which refuses \
                 while a page or piece still places it), then run this again; detaching copies \
                 the keys onto the page, so run this after it. Going back to an older program \
                 before that hides each of these pieces on every page that links it.",
                names.join("; ")
            );
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)] // one argument per flag of the command
async fn pack_apply(
    config: Config,
    name: &str,
    vars: Option<&Path>,
    direction: Option<&str>,
    dry_run: bool,
    demo: bool,
    colours: karb_server::recipe::RecipeTheme,
    public_sample: bool,
    edited: bool,
) -> anyhow::Result<()> {
    use karb_server::pack::{self, PackChange, PackVars};
    // A directory `karb home export` wrote is applied as it is: it has no
    // placeholders, looks or sample people.
    if karb_server::home_apply::is_export(Path::new(name)) {
        anyhow::ensure!(
            vars.is_none()
                && direction.is_none()
                && !demo
                && !public_sample
                && colours == Default::default(),
            "--vars, --direction, --demo, --primary, --accent and --public-sample do not apply to a site export"
        );
        let caps = karb_server::app::capabilities(&config)?;
        let mut modules: Vec<Box<dyn karb_core::module::Module>> =
            vec![Box::new(karb_core::site::SiteModule)];
        modules.extend(karb_modules::all());
        let state = karb_server::app::build_state(config, modules, caps).await?;
        let report =
            karb_server::home_apply::apply(&state, Path::new(name), dry_run, edited).await?;
        for line in &report.differs {
            println!("edited: {line}");
        }
        for change in &report.changes {
            println!("{change}");
        }
        for line in &report.to_enter {
            println!("to enter: {line}");
        }
        if dry_run {
            eprintln!("dry run: nothing written");
        }
        return Ok(());
    }
    anyhow::ensure!(!edited, "--edited is for a site export");
    // All are read before the site is opened: a bad file or an unknown
    // direction changes nothing.
    let written = pack::load(name)?;
    let mut pack = pack::directed(&written, direction)?;
    if colours != Default::default() {
        karb_server::recipe::themed(&mut pack, &colours)?;
    }
    if let Some(chosen) = pack::directions(&written)
        .into_iter()
        .find(|c| Some(c.id.as_str()) == direction)
    {
        println!("direction {}: {}", chosen.id, chosen.label);
    }
    let client_file = vars.is_some();
    let vars = match vars {
        Some(path) => PackVars::from_file(path)?,
        None => PackVars::default(),
    };
    for note in pack::arrange(&mut pack, &vars)? {
        println!("{note}");
    }
    // A details file without sample data is a customer's own site.
    if client_file
        && !demo
        && !public_sample
        && vars.open.is_none()
        && pack::without_sample_hours(&mut pack)
    {
        println!(
            "booking hours: none were given, so the pack's sample hours are not added \
             and booking offers no times until they are set"
        );
        println!(
            "to enter: booking hours (send `open` in the order, or set them in the dashboard)"
        );
    }
    let want_demo = demo;
    let demo = match demo {
        true => karb_server::pack_demo::Demo::of(&pack)?,
        false => None,
    };
    if want_demo && demo.is_none() {
        println!("pack {} has no demo data", pack.id);
    }
    // `--demo` marks the site a sample even when the pack has no demo rows.
    let demo = want_demo.then(|| demo.unwrap_or_default());
    let caps = karb_server::app::capabilities(&config)?;
    let mut modules: Vec<Box<dyn karb_core::module::Module>> =
        vec![Box::new(karb_core::site::SiteModule)];
    modules.extend(karb_modules::all());
    let state = karb_server::app::build_state(config, modules, caps).await?;
    // Hours are only ever added, so a second set would offer the times of
    // both: a site that has some keeps them as they are.
    if vars.open.is_some() {
        let has = karb_server::booking_facts::has_any_hours(&state.pool).await?;
        if has && pack::without_sample_hours(&mut pack) {
            println!("booking hours: the site already has some; they are left as they are");
        }
    }
    let changes =
        karb_server::pack_demo::apply(&state, &pack, &vars, demo.as_ref(), dry_run).await?;
    for change in &changes {
        println!("{change}");
    }
    if client_file && !want_demo && !dry_run {
        let left = pack::sample_strings(&state).await?;
        if !left.is_empty() {
            println!("sample text still on the site:");
            left.iter().for_each(|line| println!("{line}"));
        }
    }
    if client_file
        && !want_demo
        && !public_sample
        && !dry_run
        && let Some(line) = pack::owner_alerts(&state, &vars).await?
    {
        println!("{line}");
    }
    // After the pack: a refused apply switches nothing.
    if public_sample {
        println!(
            "{}",
            karb_server::sample_site::apply_switch(&state, dry_run).await?
        );
    }
    if dry_run {
        let added: Vec<String> = changes
            .iter()
            .filter_map(|c| match c {
                PackChange::Added { kind, slug } => Some(format!("{kind} {slug}:")),
                PackChange::Kept { .. } => None,
            })
            .collect();
        let shown = match demo.as_ref() {
            Some(demo) => karb_server::pack_demo::effective(&pack, demo)?,
            None => pack,
        };
        for line in pack::preview(&shown, &vars)? {
            if added
                .iter()
                .any(|a| line.trim_start().starts_with(a.as_str()))
            {
                println!("{line}");
            }
        }
        eprintln!("dry run: nothing written");
    }
    Ok(())
}

/// `karb pack demo-remove`. Runs beside a serving site, as `pack apply` does.
async fn pack_demo_remove(
    config: Config,
    name: Option<&str>,
    opts: karb_server::pack_demo_remove::Options,
) -> anyhow::Result<()> {
    let db_file = config.data_dir.join(db::DB_FILE);
    anyhow::ensure!(db_file.exists(), "no database at {}", db_file.display());
    let pack = name.map(karb_server::pack::load).transpose()?;
    let caps = karb_server::app::capabilities(&config)?;
    let mut modules: Vec<Box<dyn karb_core::module::Module>> =
        vec![Box::new(karb_core::site::SiteModule)];
    modules.extend(karb_modules::all());
    let state = karb_server::app::build_state(config, modules, caps).await?;
    let pack = pack.or_else(|| karb_server::pack_demo_remove::marked_pack(&state));
    karb_server::pack_demo_remove::run(&state, pack.as_ref(), opts, &mut |line| println!("{line}"))
        .await?;
    if opts.dry_run {
        eprintln!("dry run: nothing written");
    }
    Ok(())
}

/// `karb pack directions`: the choices, for a person or for a form.
fn pack_directions(name: &str, json: bool) -> anyhow::Result<()> {
    use karb_server::pack;
    let pack = pack::load(name)?;
    // Refuses a pack whose directions are not well formed.
    pack::directed(&pack, None)?;
    let choices = pack::directions(&pack);
    if json {
        println!("{}", serde_json::to_string_pretty(&choices)?);
    } else {
        for c in choices {
            println!("{}\t{}\t{}", c.id, c.label, c.about);
        }
    }
    Ok(())
}

fn read_password() -> anyhow::Result<String> {
    let mut line = String::new();
    std::io::stdin()
        .lock()
        .read_line(&mut line)
        .context("reading password from stdin")?;
    let password = line.trim_end_matches(['\r', '\n']).to_owned();
    if password.is_empty() {
        bail!("empty password on stdin");
    }
    Ok(password)
}

async fn serve(config: Config) -> anyhow::Result<()> {
    let bind = config.bind;
    if let Some(w) = karb_server::app::proxy_warning(&config) {
        tracing::warn!("{w}");
    }
    let (app, state) = karb_server::app::build_app(config).await?;
    let listener = tokio::net::TcpListener::bind(bind)
        .await
        .with_context(|| format!("binding {bind}"))?;
    tracing::info!(
        accepts_leads = karb_modules::ACCEPTS_LEADS,
        "listening on {}",
        listener.local_addr()?
    );
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<std::net::SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown())
    .await?;
    // Counts buffered since the last tick would otherwise be lost.
    match state.analytics.flush(&state.pool).await {
        Ok(n) => tracing::info!(keys = n, "analytics flushed"),
        Err(e) => tracing::warn!(error = %e, "analytics flush at shutdown failed"),
    }
    if let Err(e) = state.bazdid.flush(&state.pool, state.clock.now()).await {
        tracing::warn!(error = %e, "bazdid flush at shutdown failed");
    }
    Ok(())
}

async fn shutdown() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let term = async {
        if let Ok(mut s) = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            s.recv().await;
        }
    };
    #[cfg(not(unix))]
    let term = std::future::pending::<()>();
    tokio::select! { _ = ctrl_c => {}, _ = term => {} }
    tracing::info!("shutting down");
}
