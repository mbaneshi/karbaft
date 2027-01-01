//! The home page without a page of its own, the blog and one post.

use crate::render::Renderer;
use minijinja::{Value, context, value::Serde};
use serde::Serialize;

/// `home.html`: a site with no home page of its own.
pub fn home_html(
    renderer: &Renderer,
    site: Value,
    theme: Value,
) -> Result<String, minijinja::Error> {
    renderer.render("home.html", context! { site, theme })
}

/// `blog.html`: the list of posts, in the order given.
pub fn blog_html<P: Serialize>(
    renderer: &Renderer,
    site: Value,
    theme: Value,
    posts: &[P],
) -> Result<String, minijinja::Error> {
    let posts = Value::from(Serde(posts));
    renderer.render("blog.html", context! { site, theme, posts })
}

/// `post.html`: one post.
pub fn post_html<P: Serialize>(
    renderer: &Renderer,
    site: Value,
    theme: Value,
    post: &P,
) -> Result<String, minijinja::Error> {
    let post = Value::from(Serde(post));
    renderer.render("post.html", context! { site, theme, post })
}
