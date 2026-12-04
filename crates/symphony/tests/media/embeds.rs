//! MockupEmbedTest: an `.html` mockup in a document is a media item the client draws, not markup;
//! every other picture and link stays what markdown made of it (`drawn.rs` has the files a plugin's
//! renderer draws).

use symphony::render::{MOCKUP_NATIVE, MOCKUP_SANDBOX, Media, Render, is_mockup};

use super::Tree;

fn media(text: &str, doc_path: &str) -> (String, Vec<Media>) {
    let tree = Tree::new();
    let sections = Render::new(&tree.root).sections(text, doc_path);
    (
        sections.iter().map(|s| s.html.clone()).collect(),
        sections.into_iter().flat_map(|s| s.media).collect(),
    )
}

fn mockup(src: &str, label: &str) -> Media {
    Media::Mockup {
        src: src.into(),
        label: label.into(),
    }
}

#[test]
fn an_image_to_an_html_file_is_a_mockup_not_an_img() {
    let (html, items) = media("![Flight HUD A](/ui/mockups/hud.html)\n", "docs/A.md");
    assert_eq!(items, [mockup("/ui/mockups/hud.html", "Flight HUD A")]);
    assert!(!html.contains("<img"), "{html}");
    assert!(
        html.contains("data-media=\"0\" data-kind=\"mockup\""),
        "{html}"
    );
}

#[test]
fn the_frame_is_the_native_size_in_a_sandbox_of_scripts_only() {
    assert_eq!(MOCKUP_NATIVE, (1280, 800));
    assert_eq!(MOCKUP_SANDBOX, "allow-scripts");
}

#[test]
fn a_mockup_without_alt_text_is_named_by_its_file() {
    assert_eq!(
        media("![](/ui/mockups/hud.html)\n", "docs/A.md").1,
        [mockup("/ui/mockups/hud.html", "hud.html")]
    );
}

#[test]
fn a_relative_mockup_resolves_against_its_page() {
    assert_eq!(
        media("![c](mockups/c.html)\n", "docs/pictures/UI.md").1,
        [mockup("/docs/pictures/mockups/c.html", "c")]
    );
    assert_eq!(
        media("![u](../ui/hud.html)\n", "docs/A.md").1,
        [mockup("/ui/hud.html", "u")]
    );
}

#[test]
fn a_png_image_is_untouched() {
    let (html, items) = media("![x](../artifacts/x.png)\n", "docs/A.md");
    assert!(html.contains("src=\"../artifacts/x.png\""), "{html}");
    assert!(items.is_empty());
}

#[test]
fn a_link_to_an_html_file_stays_a_link() {
    let (html, items) = media("[the mockup](/ui/mockups/hud.html)\n", "docs/A.md");
    assert!(html.contains("href=\"/ui/mockups/hud.html\""), "{html}");
    assert!(items.is_empty());
}

#[test]
fn interactive_links_are_scoped_readable_media_in_their_markdown_sections() {
    let tree = Tree::new();
    tree.write(
        "symphony.toml",
        "[[entrypoints]]\nurl = \"/guide/\"\nfolder = \"manual\"\n",
    );
    tree.write("manual/views/chart one.html", "<h1>First view</h1>");
    tree.write("manual/views/two.htm", "<h1>Second view</h1>");
    let doc = "guide/area/reader.md";
    let text = "[**First** chart](../views/chart%20one.html#usage \"symphony-interactive\")\n\n[Second chart](/guide/views/two.htm \"symphony-interactive\")";
    let sections = Render::new(&tree.root).typed_sections(text, doc);
    assert_eq!(sections.len(), 2);
    for (section, path, label, fragment) in [
        (&sections[0], "chart%20one.html", "First chart", "#usage"),
        (&sections[1], "two.htm", "Second chart", ""),
    ] {
        let mut html = section.html.clone();
        let mut media = section.media.clone();
        symphony::docview::prepare_fragment(&mut html, &mut media, &tree.root, doc, "topic");
        let blocks = symphony::blocks::parse(&html, &media, doc);
        let [
            symphony_api::Block::Media {
                media: Media::Interactive { src, label: title },
            },
        ] = blocks.as_slice()
        else {
            panic!("unexpected blocks: {blocks:?}")
        };
        assert_eq!(title, label);
        assert!(
            src.starts_with(&format!("/@topic/guide/views/{path}?v=")),
            "{src}"
        );
        assert!(src.ends_with(fragment), "{src}");
    }
}

#[test]
fn an_unusable_interactive_target_leaves_a_readable_label_without_a_frame() {
    let tree = Tree::new();
    tree.write("docs/reader.md", "# Reader");
    tree.write("private.html", "outside the entrypoint");
    tree.write("docs/.hidden.html", "hidden");
    let other = Tree::new();
    std::os::unix::fs::symlink(
        other.write("outside.html", "another project"),
        tree.path("docs/elsewhere.html"),
    )
    .unwrap();
    let render = Render::new(&tree.root);
    for target in [
        "missing.html",
        "elsewhere.html",
        "/private.html",
        ".hidden.html",
        "../private.html",
        "%2e%2e/private.html",
        "reader.md",
        "https://example.org/chart.html",
        "//example.org/chart.html",
        "data:text/html,hi",
    ] {
        let source = format!("[View &amp; compare]({target} \"symphony-interactive\")");
        let sections = render.typed_sections(&source, "docs/reader.md");
        assert!(sections[0].media.is_empty(), "{target}");
        assert!(
            sections[0]
                .html
                .contains("Interactive view unavailable: View &amp; compare"),
            "{target}: {}",
            sections[0].html
        );
        assert!(!sections[0].html.contains("href="), "{target}");
    }
}

#[test]
fn only_a_named_markdown_link_in_its_own_paragraph_opens_an_interactive_view() {
    let tree = Tree::new();
    tree.write("docs/chart.html", "chart");
    let render = Render::new(&tree.root);
    let link = "[Chart](chart.html \"symphony-interactive\")";
    for source in [
        format!("Read {link} here."),
        format!("`{link}`"),
        format!("```markdown\n{link}\n```"),
        "<a href=\"chart.html\" title=\"symphony-interactive\">Chart</a>".into(),
        "[Chart](chart.html \"a different title\")".into(),
        "[](chart.html \"symphony-interactive\")".into(),
    ] {
        let sections = render.typed_sections(&source, "docs/reader.md");
        assert!(sections[0].media.is_empty(), "{source}");
    }
    assert!(matches!(
        render.typed_sections(&format!("!{link}"), "docs/reader.md")[0]
            .media
            .as_slice(),
        [Media::Mockup { .. }]
    ));
}

#[test]
fn an_html_image_in_a_code_span_stays_text() {
    assert!(
        media("write `![f](a.html)` to embed\n", "docs/A.md")
            .1
            .is_empty()
    );
}

#[test]
fn a_remote_html_target_is_not_framed() {
    assert!(
        media("![x](https://example.com/a.html)\n", "docs/A.md")
            .1
            .is_empty()
    );
}

#[test]
fn a_mockup_in_a_card_thread_message_is_media_of_the_threads_fragment() {
    let tree = Tree::new();
    let text =
        "- [ ] **hud** — x\n  [2026-10-06 10:00] agent — ![Flight HUD A](/ui/mockups/hud.html)\n";
    let threads = Render::new(&tree.root).history(text, "docs/A.md");
    assert_eq!(
        threads["hud"].media,
        [mockup("/ui/mockups/hud.html", "Flight HUD A")]
    );
}

#[test]
fn which_pictures_are_mockups() {
    for yes in ["/a/b.html", "x.HTM", "/a.html?v=3", "/a.html#top"] {
        assert!(is_mockup(yes), "{yes}");
    }
    for no in ["/a.png", "/a.html.png", "/htmlx", "https://x/a.js"] {
        assert!(!is_mockup(no), "{no}");
    }
}

#[test]
fn each_feature_uses_its_own_manifest_title_status_and_shareable_id() {
    let tree = Tree::new();
    tree.write(
        "symphony.toml",
        "[[entrypoints]]\nurl = \"/guide/\"\nfolder = \"manual\"\n",
    );
    tree.write("manual/charts/atlas.html", "atlas");
    tree.write("manual/charts/atlas.cards.json",r#"{"t:line":{"title":"Line [comments]","status":"Partly implemented"},"a:run":{"title":"Run","status":"Review pending"}}"#);
    let doc = "guide/reader.md";
    let text = "[First](charts/atlas.html#v=card&f=t%3Aline \"symphony-feature\")\n\n[Second](/guide/charts/atlas.html?raw#v=card&f=a%3Arun \"symphony-feature\")";
    let sections = Render::new(&tree.root).typed_sections(text, doc);
    assert_eq!(sections.len(), 2);
    for (section, (id, title, state)) in sections.into_iter().zip([
        ("t%3Aline", "Line [comments]", "Partly implemented"),
        ("a%3Arun", "Run", "Review pending"),
    ]) {
        let mut html = section.html;
        let mut media = section.media;
        symphony::docview::prepare_fragment(&mut html, &mut media, &tree.root, doc, "topic");
        let [Media::Feature { src, label, status }] = media.as_slice() else {
            panic!("{media:?} {html}")
        };
        assert!(
            src.starts_with("/@topic/guide/charts/atlas.html?v="),
            "{src}"
        );
        assert!(src.ends_with(&format!("#v=card&f={id}")), "{src}");
        assert_eq!((label.as_str(), status.as_str()), (title, state));
        assert!(matches!(
            symphony::blocks::parse(&html, &media, doc).as_slice(),
            [symphony_api::Block::Media {
                media: Media::Feature { .. }
            }]
        ));
    }
}

#[test]
fn a_feature_with_an_unavailable_record_or_an_outside_manifest_stays_readable() {
    let tree = Tree::new();
    let other = Tree::new();
    tree.write("docs/chart.html", "Chart");
    let target = other.write(
        "data.json",
        r#"{"id":{"title":"Outside","status":"Secret"}}"#,
    );
    std::os::unix::fs::symlink(target, tree.path("docs/chart.cards.json")).unwrap();
    let doc = "docs/reader.md";
    let render = Render::new(&tree.root);
    let check = |target: &str| {
        let text = format!("[Open chart]({target} \"symphony-feature\")");
        let section = &render.typed_sections(&text, doc)[0];
        assert!(section.media.is_empty(), "{text}");
        assert!(
            section.html.contains("Feature unavailable: Open chart"),
            "{}",
            section.html
        );
    };
    check("chart.html#v=card&f=id");
    std::fs::remove_file(tree.path("docs/chart.cards.json")).unwrap();
    check("chart.html#v=card&f=id");
    tree.write("docs/chart.cards.json", "not JSON");
    check("chart.html#v=card&f=id");
    tree.write(
        "docs/chart.cards.json",
        r#"{"id":{"title":"One","status":" "}}"#,
    );
    check("chart.html#v=card&f=id");
    for target in [
        "chart.html#v=card&f=none",
        "chart.html?bad#v=card&f=id",
        "chart.html#v=card&f=",
        "chart.html#v=card&f=id&extra=1",
        "chart.html#v=table&f=id",
        "https://example.org/chart.html#v=card&f=id",
    ] {
        check(target);
    }
}

#[test]
fn a_cached_document_reads_a_changed_feature_status_and_newly_created_viewer() {
    let tree = Tree::new();
    tree.write(
        "docs/reader.md",
        "[Run](view.html#v=card&f=run \"symphony-feature\")",
    );
    let render = Render::new(&tree.root);
    let item = || {
        render.document("docs/reader.md").unwrap().sections[0]
            .media
            .clone()
    };
    assert!(item().is_empty());
    tree.write("docs/view.html", "<h1>Details</h1>");
    for status in ["To review", "Implemented"] {
        tree.write(
            "docs/view.cards.json",
            &format!(r#"{{"run":{{"title":"Run","status":"{status}"}}}}"#),
        );
        assert!(
            matches!(item().as_slice(), [Media::Feature {status: value,..}] if value == status)
        );
    }
}
