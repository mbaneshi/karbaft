//! A number typed on a Persian keyboard is dialled in Latin digits from every
//! place the site makes a `tel:` or `sms:` link out of typed text, and the
//! visitor reads it as typed. The booking cancel page is in `booking_flow`.

use karb_server::render::Renderer;
use minijinja::{Value, context};
use std::path::PathBuf;

const TYPED: &str = "۰۷۱-۳۲۲۲ ۲۲۲۲";
const DIALLED: &str = "href=\"tel:07132222222\"";

fn render(storefront: bool, template: &str, ctx: Value) -> String {
    let theme = storefront
        .then(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../themes/storefront"));
    Renderer::new(theme).render(template, ctx).unwrap()
}

fn site() -> Value {
    context! { name => "نمونه", home => "/", lang => "en" }
}

#[test]
fn the_contact_block_dials_both_numbers() {
    let html = render(
        false,
        "blocks/contact.html",
        context! { site => site(), block => context! { id => "c", props => context! { phone => TYPED, mobile => "۰۹۱۲ ۰۰۰ ۰۰۰۰" } } },
    );
    assert!(html.contains(DIALLED), "{html}");
    assert!(html.contains("href=\"tel:09120000000\""), "{html}");
    assert!(html.contains(TYPED), "shown as typed: {html}");
}

#[test]
fn the_header_button_dials() {
    let html = render(
        false,
        "blocks/header.html",
        context! {
            site => site(),
            menu => Vec::<Value>::new(),
            block => context! { id => "h", variant => "simple", props => context! {
                cta_label => "تماس", cta_href => format!("tel:{TYPED}") } },
        },
    );
    assert!(html.contains(DIALLED), "{html}");
}

#[test]
fn a_footer_link_dials_and_sends() {
    let html = render(
        false,
        "blocks/footer.html",
        context! {
            site => site(),
            menu => Vec::<Value>::new(),
            links => vec![
                context! { href => format!("tel:{TYPED}"), label => TYPED },
                context! { href => "sms:۰۹۱۲۰۰۰۰۰۰۰", label => "پیامک" },
            ],
            block => context! { variant => "simple", props => context! {} },
        },
    );
    assert!(html.contains(DIALLED), "{html}");
    assert!(html.contains("href=\"sms:09120000000\""), "{html}");
}

#[test]
fn the_action_bar_dials() {
    let html = render(
        false,
        "action_bar.html",
        context! { site => context! { bar => context! { call => format!("tel:{TYPED}"), call_label => "تماس" } } },
    );
    assert!(html.contains(DIALLED), "{html}");
}

#[test]
fn the_storefront_footer_dials() {
    let html = render(
        true,
        "blocks/footer.html",
        context! {
            site => site(),
            menu => Vec::<Value>::new(),
            links => Vec::<Value>::new(),
            d => context! {
                strings => context! { en => context! { explore => "Explore" } },
                contact => context! { phone => TYPED, phone_label => TYPED },
            },
            block => context! { props => context! {} },
        },
    );
    assert!(html.contains(DIALLED), "{html}");
}
