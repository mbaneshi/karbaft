//! Retrieval bench on about 1,000 chunks: search p50/p95 and the database
//! growth. Ignored by default; run it in release:
//! `cargo test -p karb-module-knowledge --release --test bench -- --ignored --nocapture`

use karb_core::sdk::json;
use karb_core::sdk::testkit::TestSite;
use karb_module_knowledge::{Filters, Knowledge, retrieve, store};
use std::time::{Duration, Instant};

const WORDS: &[&str] = &[
    "دندان",
    "ایمپلنت",
    "جرم‌گیری",
    "بلیچینگ",
    "ارتودنسی",
    "عصب‌کشی",
    "روکش",
    "لمینت",
    "کودکان",
    "نوبت",
    "هزینه",
    "بیمه",
    "شیراز",
    "معالی‌آباد",
    "پذیرش",
    "مراقبت",
    "درد",
    "لثه",
    "مسواک",
    "نخ",
    "دندان‌پزشک",
    "کلینیک",
    "تماس",
    "پیامک",
    "ساعت",
    "جمعه",
    "SEO",
    "WordPress",
    "Google",
    "۱۴۰۵",
    "۲۴",
    "ویزیت",
    "تخفیف",
    "قسط",
    "اورژانس",
    "رادیوگرافی",
    "سفید",
    "زیبایی",
    "کامپوزیت",
    "پروتز",
    "جراحی",
    "عفونت",
    "آنتی‌بیوتیک",
    "بی‌حسی",
    "حساسیت",
    "خونریزی",
    "کشیدن",
    "پوسیدگی",
    "فلوراید",
    "شیری",
];

/// A tiny deterministic generator (xorshift), so every run indexes the same text.
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 as usize
    }
    fn word(&mut self) -> &'static str {
        WORDS[self.next() % WORDS.len()]
    }
}

fn paragraph(rng: &mut Rng) -> String {
    let mut p = String::new();
    while p.chars().count() < 650 {
        p.push_str(rng.word());
        p.push(' ');
    }
    p.trim_end().to_owned()
}

async fn db_bytes(site: &TestSite) -> i64 {
    let (pages,): (i64,) = sqlx::query_as("PRAGMA page_count")
        .fetch_one(site.pool())
        .await
        .unwrap();
    let (size,): (i64,) = sqlx::query_as("PRAGMA page_size")
        .fetch_one(site.pool())
        .await
        .unwrap();
    pages * size
}

fn pct(sorted: &[Duration], p: f64) -> Duration {
    sorted[((sorted.len() - 1) as f64 * p).round() as usize]
}

#[tokio::test]
#[ignore = "bench: run in release with --ignored --nocapture"]
async fn bench_1000_chunks() {
    let site = TestSite::new(vec![Box::new(Knowledge)]).await;
    let mut conn = site.pool().acquire().await.unwrap();
    store::setup(&mut conn).await.unwrap();
    drop(conn);
    let before = db_bytes(&site).await;

    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let started = Instant::now();
    let mut text_bytes = 0usize;
    for s in 0..200 {
        // five ~650-char paragraphs: five chunks per source
        let content: Vec<String> = (0..5).map(|_| paragraph(&mut rng)).collect();
        let content = content.join("\n\n");
        text_bytes += content.len();
        site.create(
            "kb_source",
            json!({"title": format!("منبع {s}"), "content": content, "tags": "bench"}),
        )
        .await
        .unwrap();
    }
    let ingest = started.elapsed();
    let (chunks,): (i64,) = sqlx::query_as("SELECT count(*) FROM knowledge_chunk")
        .fetch_one(site.pool())
        .await
        .unwrap();
    let after = db_bytes(&site).await;
    let by_table: Vec<(String, i64)> = sqlx::query_as(
        "SELECT name, sum(pgsize) FROM dbstat GROUP BY name ORDER BY 2 DESC LIMIT 8",
    )
    .fetch_all(site.pool())
    .await
    .unwrap_or_default();
    println!("largest objects (bytes): {by_table:?}");

    let queries: Vec<String> = (0..300)
        .map(|i| match i % 3 {
            0 => rng.word().to_owned(),
            1 => format!("{} {}", rng.word(), rng.word()),
            _ => format!("\"{} {}\"", rng.word(), rng.word()),
        })
        .collect();
    let mut conn = site.pool().acquire().await.unwrap();
    let mut times = Vec::new();
    let mut found = 0usize;
    for q in &queries {
        let t = Instant::now();
        let hits = retrieve(&mut conn, q, &Filters::default(), 4000, true)
            .await
            .unwrap();
        times.push(t.elapsed());
        found += usize::from(!hits.is_empty());
    }
    times.sort();

    println!(
        "knowledge bench: {chunks} chunks from 200 sources, {:.1} KiB of text, ingest {:?}\n\
         db growth {:.1} KiB ({:.2}x the text)\n\
         search over {} queries ({} with hits): p50 {:?}, p95 {:?}, max {:?}",
        text_bytes as f64 / 1024.0,
        ingest,
        (after - before) as f64 / 1024.0,
        (after - before) as f64 / text_bytes as f64,
        queries.len(),
        found,
        pct(&times, 0.50),
        pct(&times, 0.95),
        times.last().unwrap(),
    );
    assert!(chunks >= 900, "about 1,000 chunks, got {chunks}");
}
