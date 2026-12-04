//! Pictures that markup cannot draw: an `.html` mockup, held as a [`Media`] item, and a file a
//! renderer of the page's plugins draws, as its viewer item or its blocks.
//!
//! `![Flight HUD A](/ui/mockups/hud-a.html)` is a mockup: a sandboxed frame at its native size,
//! scaled to the card's width by the client. `![Lumen](lumen.item)` and `[Lumen](lumen.item)` are
//! drawn by the renderer of the page's plugins that lists the extension `item`, captioned `Lumen`.
//! A media item leaves `<span class="media" data-media="N" data-kind="…">` in the fragment.

use std::sync::LazyLock;

use regex::{Captures, Regex};
use symphony_api::Block;
use symphony_plugin::{Drawing, File};

use crate::markup::{is_external, quote, target, unescape, unquote};

use super::{Ctx, Media};

/// A mockup's native size, which the frame is drawn at before it is scaled.
pub const MOCKUP_NATIVE: (u32, u32) = (1280, 800);
/// The frame's sandbox: animation only (no same-origin, no top navigation, no forms, no popups).
pub const MOCKUP_SANDBOX: &str = "allow-scripts";

static MOCKUP_IMG: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?i)<img\b[^>]*?\bsrc="(?P<src>[^"]*\.html?(?:[?#][^"]*)?)"[^>]*?>"#)
        .expect("the mockup pattern")
});
static FILE_IMG: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?i)<img\b[^>]*?\bsrc="(?P<src>[^"]*)"[^>]*?>"#).expect("the picture pattern")
});
static FILE_LINK: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)<a\b[^>]*?\bhref="(?P<src>[^"]*)"[^>]*>(?P<text>.*?)</a>"#)
        .expect("the link pattern")
});
static ALT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"\balt="([^"]*)""#).expect("the alt pattern"));
static TAGS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<[^>]+>").expect("the tag pattern"));

fn file_name(url: &str) -> String {
    url.split(['?', '#'])
        .next()
        .unwrap_or("")
        .rsplit('/')
        .next()
        .unwrap_or("")
        .to_string()
}

fn placeholder(kind: &str, n: usize) -> String {
    format!("<span class=\"media\" data-media=\"{n}\" data-kind=\"{kind}\"></span>")
}

#[derive(serde::Deserialize)]
pub(super) struct FeatureSummary {
    title: String,
    status: String,
}

pub(super) type FeatureManifest = std::collections::HashMap<String, FeatureSummary>;

/// Read a viewer's adjacent metadata by its entrypoint route. The same bounds as the HTML viewer
/// govern the manifest, including its symlinks. Each document render reads each manifest once.
fn feature_manifest(ctx: &Ctx<'_>, route: &str) -> Option<FeatureManifest> {
    let project = crate::project::Project::of(ctx.root);
    let (viewer_entry, _) = project.html_page(ctx.root, route)?;
    let (stem, _) = route.rsplit_once('.')?;
    let manifest = format!("{stem}.cards.json");
    let (entry, inside) = project.serving(&manifest)?;
    if entry != viewer_entry || !entry.includes(inside) {
        return None;
    }
    let file = project.reachable(ctx.root, entry, inside)?;
    if !file.is_file() {
        return None;
    }
    serde_json::from_str(&crate::text::read_text(&file).ok()?).ok()
}

/// A feature's canonical route carries its stable ID in the viewer's fragment. An explicit raw
/// link works too; the client adds the file query only when it opens the dialog.
fn feature(ctx: &Ctx<'_>, route: &str, tail: &str) -> Option<Media> {
    let fragment = tail
        .strip_prefix("?raw")
        .unwrap_or(tail)
        .strip_prefix("#v=card&f=")?;
    if fragment.is_empty() || fragment.contains('&') {
        return None;
    }
    let id = unquote(fragment);
    let mut catalogs = ctx.features.borrow_mut();
    let summaries = catalogs
        .entry(route.to_owned())
        .or_insert_with(|| feature_manifest(ctx, route));
    let summary = summaries.as_ref()?.get(&id)?;
    let label = summary.title.trim();
    let status = summary.status.trim();
    if label.is_empty() || status.is_empty() {
        return None;
    }
    Some(Media::Feature {
        src: format!("/{}#v=card&f={}", quote(route, "/"), quote(&id, "")),
        label: label.into(),
        status: status.into(),
    })
}

/// A standalone directive link resolves against the document route. Only a reachable project
/// HTML page can become a frame. A feature additionally requires a summary for the exact ID.
pub(super) fn interactive(ctx: &Ctx<'_>, url: &str, label: &str, card: bool) -> String {
    use crate::markup::{dirname, escape, join, normpath};
    let (path, tail) = url.split_at(url.find(['?', '#']).unwrap_or(url.len()));
    let path = unquote(path);
    let route = if let Some(absolute) = path.strip_prefix('/') {
        normpath(absolute)
    } else {
        normpath(&join(dirname(ctx.doc_path), &path))
    };
    let label = label.trim();
    let local = !label.is_empty()
        && !is_external(&path)
        && !path.contains('\\')
        && !path.chars().any(char::is_control)
        && is_mockup(&path);
    let item = if !local {
        None
    } else if card {
        feature(ctx, &route, tail)
    } else {
        crate::project::Project::of(ctx.root)
            .html_page(ctx.root, &route)
            .map(|_| Media::Interactive {
                src: format!("/{}{tail}", quote(&route, "/")),
                label: label.into(),
            })
    };
    match item {
        Some(media) => placeholder(
            if card { "feature" } else { "interactive" },
            ctx.add_media(media),
        ),
        None => format!(
            "{} unavailable: {}",
            if card { "Feature" } else { "Interactive view" },
            escape(if label.is_empty() { url } else { label })
        ),
    }
}

/// `blocks` of the component or renderer `name` as the fragment holds them: written as HTML, in a
/// typed render inside the `<symphony-component>` the parser reads back as [`Block::Component`].
pub(super) fn blocks_html(ctx: &Ctx<'_>, name: &str, blocks: Vec<Block>) -> String {
    let mut media = |item| ctx.add_media(item);
    if ctx.typed {
        crate::blocks::write::html(
            &[Block::Component {
                kind: name.into(),
                blocks,
            }],
            &mut media,
        )
    } else if let [Block::Paragraph { spans }] = blocks.as_slice() {
        crate::blocks::write::spans_html(spans, &mut media)
    } else {
        crate::blocks::write::html(&blocks, &mut media)
    }
}

/// `body` (rendered markdown) with each local image of an `.html` file replaced by a mockup item.
pub(super) fn embed_mockups(body: &str, ctx: &Ctx<'_>) -> String {
    MOCKUP_IMG
        .replace_all(body, |found: &Captures<'_>| {
            let src = target(&found["src"], ctx.doc_path);
            if is_external(&src) {
                return found[0].to_string();
            }
            let alt = ALT
                .captures(&found[0])
                .map(|a| unescape(&a[1]))
                .unwrap_or_default();
            let label = if alt.is_empty() { file_name(&src) } else { alt };
            placeholder("mockup", ctx.add_media(Media::Mockup { src, label }))
        })
        .into_owned()
}

/// `src` with its path written as a URL path, its query and fragment kept as they are.
fn file_url(src: &str) -> String {
    let (path, rest) = src.split_at(src.find(['?', '#']).unwrap_or(src.len()));
    format!("{}{rest}", quote(&unquote(path), "/:"))
}

/// The file `src` (resolved against the page) captioned `label`, as the renderer of the page's
/// plugins that lists its extension draws it; `None` when none does or `src` is another site's,
/// which stays a link. A renderer's problem is shown in the file's place.
fn drawn(src: &str, label: &str, ctx: &Ctx<'_>) -> Option<String> {
    if is_external(src) {
        return None;
    }
    let renderer = crate::renderers::renderer_of(ctx.plugins, src)?;
    let path = file_url(src);
    let label = if label.is_empty() {
        file_name(&unquote(src))
    } else {
        label.to_string()
    };
    let file = File {
        src: &path,
        label: &label,
    };
    Some(match renderer.draw(&ctx.page, &file) {
        Ok(Drawing::Viewer(viewer)) => placeholder(
            "viewer",
            ctx.add_media(Media::Viewer {
                src: path,
                label,
                poster: None,
                viewer,
            }),
        ),
        Ok(Drawing::Blocks(blocks)) => blocks_html(ctx, renderer.name(), blocks),
        // A way of drawing a later minor of the kit adds, with nothing here that draws it yet.
        Ok(_) => blocks_html(
            ctx,
            renderer.name(),
            vec![crate::plugins::error(
                "this Symphony cannot show how its renderer draws it",
            )],
        ),
        Err(problem) => blocks_html(ctx, renderer.name(), vec![crate::plugins::error(&problem)]),
    })
}

/// `body` with each image and link to a file a plugin's renderer draws replaced by its drawing.
fn embed_files(body: &str, ctx: &Ctx<'_>) -> String {
    if ctx.plugins.list().iter().all(|p| p.renderers().is_empty()) {
        return body.to_string();
    }
    // Links first: a viewer may carry a download link of its own, which a later link pass would
    // draw again.
    let linked = FILE_LINK.replace_all(body, |found: &Captures<'_>| {
        let text = unescape(&TAGS.replace_all(&found["text"], ""));
        drawn(&target(&found["src"], ctx.doc_path), &text, ctx)
            .unwrap_or_else(|| found[0].to_string())
    });
    FILE_IMG
        .replace_all(&linked, |found: &Captures<'_>| {
            let alt = ALT
                .captures(&found[0])
                .map(|a| unescape(&a[1]))
                .unwrap_or_default();
            drawn(&target(&found["src"], ctx.doc_path), &alt, ctx)
                .unwrap_or_else(|| found[0].to_string())
        })
        .into_owned()
}

/// The rendered markdown with its mockups held as media and its plugin-drawn files drawn.
pub(super) fn embed(body: &str, ctx: &Ctx<'_>) -> String {
    embed_mockups(&embed_files(body, ctx), ctx)
}

/// Whether the picture at `src` is an `.html` mockup, which an `<img>` cannot draw.
pub fn is_mockup(src: &str) -> bool {
    let path = src
        .split('?')
        .next()
        .unwrap_or("")
        .split('#')
        .next()
        .unwrap_or("")
        .to_lowercase();
    path.ends_with(".html") || path.ends_with(".htm")
}
