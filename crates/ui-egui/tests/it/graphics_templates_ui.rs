//! Essential Graphics ▸ Browse (Graphics Templates), the template properties in the Edit tab and
//! the Export As Motion Graphics Template / Replace Fonts dialogs, driven headless through the
//! control channel (like `graphics_ui.rs`). With `FILMCRAFT_UI_SHOTS=<dir>` it also renders the
//! UI with wgpu and writes PNGs there for review.

use crate::support::{Drive, builder, demo_session, driver, save_shot, start, with_shots};
use craft::host::Files;
use egui_kittest::kittest::{NodeT, Queryable};
use serde_json::json;

driver!(Driver);

impl Driver {
    fn demo(data: &str) -> Self {
        Self::demo_with_files(data).0
    }
    fn demo_with_files(data: &str) -> (Self, std::sync::Arc<craft::host::ScriptedFiles>) {
        let mut session = demo_session();
        let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let dir = std::env::temp_dir().join(format!("filmcraft-gfx-ui-{data}-{}-{nonce}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        session.prefs_path = Some(dir.join("prefs.json"));
        let (tx, rx) = std::sync::mpsc::channel();
        let app = filmcraft_ui_egui::FilmcraftApp::new(session, &egui::Context::default()).with_control(rx);
        let files = std::sync::Arc::new(craft::host::ScriptedFiles::held());
        let host_files = files.clone();
        let harness = with_shots(builder()).build_eframe(move |cc| {
            let mut services = filmcraft_ui_egui::framework::HostServices::headless();
            services.files = host_files;
            filmcraft_ui_egui::framework::install_headless_with(&cc.egui_ctx, std::sync::Arc::new(craft::window::system::NoWindows), services);
            app
        });
        (start(Driver { harness, tx }), files)
    }
    fn shot(&mut self, name: &str) {
        save_shot(self, 8, &format!("{name}.png"));
    }
    fn clips_named(&mut self, name: &str) -> Vec<u64> {
        let q = self.exec("sequence.inspect", json!({}));
        let mut out = Vec::new();
        for t in q["video"].as_array().cloned().unwrap_or_default() {
            for c in t["items"].as_array().cloned().unwrap_or_default() {
                if c["name"] == name {
                    out.push(c["clip"].as_u64().unwrap());
                }
            }
        }
        out
    }
}

#[test]
fn browse_search_apply_and_edit_template_properties() {
    let mut d = Driver::demo("browse");
    d.exec("playhead.set", json!({"seconds": 600}));
    let tagged = d.exec("graphics.newText", json!({"text": "Tagged"}));
    d.exec("graphics.template.export", json!({"clip": tagged["clip"], "name": "Unique Sample", "tags": ["quartzneedle"]}));
    d.ok("ui.set", json!({"workspace": "Captions and Graphics"}));
    d.ok("ui.menu.invoke", json!({"id": "window.panel.EssentialGraphics"}));
    d.ok("ui.set", json!({"gfxTemplates": {"tab": "browse"}}));
    d.frames(4);
    let items = d.ids("gfxTemplates.item.");
    assert!(items.len() >= 8, "built-in templates listed: {items:?}");
    assert!(items.contains(&"gfxTemplates.item.builtin:end-credits-roll".to_string()));
    d.shot("templates-browse");
    // search narrows the list
    d.ok("ui.click", json!({"id": "gfxTemplates.search"}));
    d.ok("ui.type", json!({"text": "credits"}));
    d.frames(3);
    assert_eq!(d.ids("gfxTemplates.item."), vec!["gfxTemplates.item.builtin:end-credits-roll"]);
    d.ok("ui.click", json!({"id": "gfxTemplates.search"}));
    d.ok("ui.key", json!({"key": "Cmd+A"}));
    d.ok("ui.type", json!({"text": "quartzneedle"}));
    d.frames(3);
    assert_eq!(d.ids("gfxTemplates.item."), vec!["gfxTemplates.item.user:unique-sample"]);
    d.ok("ui.click", json!({"id": "gfxTemplates.search"}));
    d.ok("ui.key", json!({"key": "Cmd+A"}));
    // narrow again to the built-in, so the apply step below picks it from the filtered list
    d.ok("ui.type", json!({"text": "credits"}));
    d.frames(3);
    // select and apply
    d.exec("playhead.set", json!({"seconds": 300}));
    d.ok("ui.click", json!({"id": "gfxTemplates.item.builtin:end-credits-roll"}));
    d.ok("ui.click", json!({"id": "gfxTemplates.apply"}));
    d.frames(3);
    let clips = d.clips_named("End Credits – Roll");
    assert_eq!(clips.len(), 1, "applied once");
    // the Edit tab shows the template's properties; editing one runs graphics.template.set
    d.ok("ui.set", json!({"gfxTemplates": {"tab": "edit", "browser": {"filter": ""}}}));
    d.frames(3);
    let ctl = d.ids("gfxTemplates.control.");
    assert!(ctl.contains(&"gfxTemplates.control.heading".to_string()), "{ctl:?}");
    d.shot("templates-edit");
    d.ok("ui.click", json!({"id": "gfxTemplates.control.heading"}));
    d.ok("ui.key", json!({"key": "Cmd+A"}));
    d.ok("ui.type", json!({"text": "THANKS"}));
    d.frames(2);
    let c = d.exec("graphics.template.controls", json!({"clip": clips[0]}));
    assert_eq!(c["controls"][0]["value"], "THANKS", "{c}");
    // the roll options are in Responsive Design - Time (no layer selected)
    d.exec("graphics.selectLayer", json!({"clip": clips[0], "layers": []}));
    d.frames(3);
    assert!(d.ids("graphics.roll.").contains(&"graphics.roll.startOffScreen".to_string()));
    assert!(d.ids("graphics.time.").contains(&"graphics.time.intro".to_string()));
}

#[test]
fn basic_title_from_browse_creates_one_editable_text_layer() {
    let name = "Title – Basic";
    let mut d = Driver::demo("basic-title");
    d.ok("ui.set", json!({"workspace": "Captions and Graphics"}));
    d.ok("ui.menu.invoke", json!({"id": "window.panel.EssentialGraphics"}));
    d.ok("ui.set", json!({"gfxTemplates": {"tab": "browse", "category": "Titles", "browser": {"filter": "basic"}}}));
    d.frames(4);
    assert_eq!(d.ids("gfxTemplates.item."), vec!["gfxTemplates.item.builtin:title-basic"]);
    d.exec("playhead.set", json!({"seconds": 300}));
    // The card is in the accessibility tree by its name, as a selectable option of the template list (the
    // framework's tile grid owns its role, focus and keyboard), and not selected yet.
    let selected =
        |harness: &crate::support::AppHarness, on: bool| harness.query_all_by_label_contains(name).any(|node| node.accesskit_node().is_selected() == Some(on));
    assert!(selected(&d.harness, false), "the card is listed, unselected");
    d.ok("ui.click", json!({"id": "gfxTemplates.item.builtin:title-basic"}));
    d.frames(2);
    assert!(selected(&d.harness, true), "the card says it is selected");
    d.shot("basic-title-browse");
    // Apply is reached and pressed by keyboard.
    d.harness.get_by_label("Apply").focus();
    d.frames(2);
    assert!(d.harness.get_by_label("Apply").is_focused());
    d.ok("ui.key", json!({"key": "Enter"}));
    d.frames(3);

    let clips = d.clips_named(name);
    assert_eq!(clips.len(), 1, "applied once");
    let clip = clips[0];
    let graphic = d.exec("graphics.list", json!({"clip": clip}));
    let layers = graphic["layers"].as_array().unwrap();
    assert_eq!(layers.len(), 1, "{graphic}");
    assert_eq!(layers[0]["kind"], "text", "{graphic}");
    assert_eq!(layers[0]["text"], "Title", "{graphic}");

    d.ok("ui.click", json!({"id": "gfxTemplates.control.title"}));
    d.ok("ui.key", json!({"key": "Cmd+A"}));
    d.ok("ui.type", json!({"text": "Opening title"}));
    d.frames(2);
    let edited = d.exec("graphics.list", json!({"clip": clip}));
    assert_eq!(edited["layers"][0]["text"], "Opening title", "{edited}");
}

#[test]
fn drag_template_onto_the_timeline() {
    let mut d = Driver::demo("drag");
    d.ok("ui.set", json!({"workspace": "Captions and Graphics"}));
    d.ok("ui.menu.invoke", json!({"id": "window.panel.EssentialGraphics"}));
    d.ok("ui.set", json!({"gfxTemplates": {"tab": "browse", "browser": {"filter": "tag"}}}));
    d.frames(4);
    let before = d.clips_named("Callout – Tag").len();
    d.ok("ui.drag", json!({"from": {"id": "gfxTemplates.item.builtin:callout-tag"}, "to": {"id": "timeline.tracks", "fx": 0.85, "fy": 0.08}, "steps": 16}));
    d.frames(4);
    assert_eq!(d.clips_named("Callout – Tag").len(), before + 1, "dropped on the timeline");
}

#[test]
fn export_dialog_and_install_round_trip() {
    let mut d = Driver::demo("export");
    d.exec("playhead.set", json!({"seconds": 300}));
    let r = d.exec("graphics.newText", json!({"text": "Exported Title"}));
    assert!(r["clip"].as_u64().is_some());
    // the menu item opens the dialog
    let v = d.exec("graphics.template.export", json!({}));
    assert_eq!(v["dialog"], "exportTemplate");
    d.frames(3);
    assert!(d.ids("exportTemplate.").contains(&"exportTemplate.ok".to_string()));
    let st = d.ok("ui.inspect", json!({}));
    assert!(st["dialogs"].as_array().unwrap().iter().any(|dialog| dialog["key"] == "exportTemplate"), "{st}");
    d.ok("ui.dialog.set", json!({"dialog": "top", "field": "name", "value": "UI Title"}));
    d.ok("ui.dialog.set", json!({"dialog": "top", "field": "control.0.name", "value": "Title text"}));
    d.ok("ui.click", json!({"id": "exportTemplate.ok"}));
    d.frames(3);
    let list = d.exec("graphics.template.list", json!({"source": "user"}));
    assert_eq!(list[0]["name"], "UI Title", "{list}");
    assert_eq!(list[0]["controls"][0]["kind"], "text");
    assert_eq!(list[0]["controls"][0]["name"], "Title text");
    // the new template shows in Browse
    d.ok("ui.set", json!({"workspace": "Captions and Graphics"}));
    d.ok("ui.menu.invoke", json!({"id": "window.panel.EssentialGraphics"}));
    d.ok("ui.set", json!({"gfxTemplates": {"tab": "browse", "browser": {"filter": ""}}}));
    d.frames(4);
    assert!(d.ids("gfxTemplates.item.").contains(&"gfxTemplates.item.user:ui-title".to_string()));
    // Replace Fonts dialog
    let v = d.exec("file.replaceFonts", json!({}));
    assert_eq!(v["dialog"], "replaceFonts");
    d.frames(3);
    assert!(d.ids("replaceFonts.").contains(&"replaceFonts.ok".to_string()));
    d.ok("ui.dialog.set", json!({"dialog": "top", "fields": [{"field": "from", "value": "Inter"}, {"field": "to", "value": "Noto Serif"}]}));
    d.frames(2);
    d.ok("ui.click", json!({"id": "replaceFonts.ok"}));
    d.frames(2);
    let used = d.exec("graphics.fonts.used", json!({}));
    assert!(used.as_array().unwrap().iter().any(|f| f["family"] == "Noto Serif"), "{used}");
}

#[test]
fn creator_categories_switch_titles_stickers_and_the_full_template_library() {
    let mut d = Driver::demo("creator-categories");
    d.ok("ui.set", json!({"workspace": "Editing"}));
    d.frames(4);

    let categories = d.ids("creator.category.");
    assert!(categories.contains(&"creator.category.text".to_string()), "{categories:?}");
    assert!(categories.contains(&"creator.category.stickers".to_string()), "{categories:?}");
    assert!(categories.contains(&"creator.category.templates".to_string()), "{categories:?}");

    // Text opens the actual title templates.
    d.ok("ui.click", json!({"id": "creator.category.text"}));
    d.frames(4);
    let title_items = d.ids("gfxTemplates.item.");
    assert!(title_items.contains(&"gfxTemplates.item.builtin:title-basic".to_string()));
    for id in ["title-editorial", "title-frame", "title-quote"] {
        assert!(title_items.contains(&format!("gfxTemplates.item.builtin:{id}")), "{id} is in the Text library: {title_items:?}");
    }

    // A selection from Text must not survive when the library switches to Stickers.
    d.ok("ui.click", json!({"id": "gfxTemplates.item.builtin:title-basic"}));
    d.frames(2);
    d.ok("ui.click", json!({"id": "creator.category.stickers"}));
    d.frames(4);
    let sticker_library = d.exec("graphics.template.list", json!({"category": "Stickers"}));
    let sticker_library = sticker_library.as_array().expect("sticker library");
    assert_eq!(sticker_library.len(), 16, "all sixteen original stickers are registered");
    for id in ["sticker-new", "sticker-subscribe", "sticker-like", "sticker-bonus", "sticker-limited", "sticker-play", "sticker-warning"] {
        let expected = format!("builtin:{id}");
        assert!(sticker_library.iter().any(|entry| entry["id"].as_str() == Some(expected.as_str())), "{id} is in the sticker library: {sticker_library:?}");
    }
    assert!(!sticker_library.iter().any(|entry| entry["id"] == "builtin:title-basic"));

    // The grid virtualizes cards outside the current viewport. Search for a card before
    // asserting it is interactable instead of assuming every card is mounted simultaneously.
    d.ok("ui.set", json!({"gfxTemplates": {"browser": {"filter": "new"}}}));
    d.frames(4);
    assert!(d.has("gfxTemplates.item.builtin:sticker-new"), "the New sticker appears in the filtered grid");

    d.exec("playhead.set", json!({"seconds": 300}));
    d.ok("ui.click", json!({"id": "gfxTemplates.apply"}));
    d.frames(2);
    assert!(d.clips_named("Title – Basic").is_empty(), "Apply must not place the title hidden by the new category");

    // A sticker is a real two-layer graphic and its text remains editable after placement.
    d.ok("ui.click", json!({"id": "gfxTemplates.item.builtin:sticker-new"}));
    d.ok("ui.click", json!({"id": "gfxTemplates.apply"}));
    d.frames(3);
    let clips = d.clips_named("Sticker – New");
    assert_eq!(clips.len(), 1, "the sticker was placed once");
    let clip = clips[0];
    let graphic = d.exec("graphics.list", json!({"clip": clip}));
    let layers = graphic["layers"].as_array().expect("graphic layers");
    assert_eq!(layers.len(), 2, "badge and label are separate editable layers");
    assert!(layers.iter().any(|layer| layer["text"] == "NEW"), "{graphic}");

    d.ok("ui.click", json!({"id": "gfxTemplates.control.label"}));
    d.ok("ui.key", json!({"key": "Cmd+A"}));
    d.ok("ui.type", json!({"text": "WELCOME"}));
    d.frames(2);
    let edited = d.exec("graphics.list", json!({"clip": clip}));
    assert!(edited["layers"].as_array().unwrap().iter().any(|layer| layer["text"] == "WELCOME"), "{edited}");

    // Templates opens the complete library, not a fixed Text or Sticker subset.
    d.ok("ui.click", json!({"id": "creator.category.templates"}));
    d.frames(4);
    let all_templates = d.exec("graphics.template.list", json!({}));
    let all_templates = all_templates.as_array().expect("full template library");
    for id in ["builtin:title-basic", "builtin:lower-third-slab", "builtin:lower-third-broadcast", "builtin:lower-third-compact", "builtin:sticker-new"] {
        assert!(all_templates.iter().any(|entry| entry["id"].as_str() == Some(id)), "{id} in the full library: {all_templates:?}");
    }

    d.ok("ui.set", json!({"gfxTemplates": {"browser": {"filter": "broadcast"}}}));
    d.frames(4);
    assert!(d.has("gfxTemplates.item.builtin:lower-third-broadcast"), "the full-library search exposes the Broadcast lower third");
}

/// New title presets are real multi-layer graphics and keep their text controls editable after placement.
#[test]
fn creator_editorial_title_places_and_edits_its_headline() {
    let mut d = Driver::demo("creator-editorial-title");
    d.ok("ui.set", json!({"workspace": "Editing"}));
    d.frames(4);
    d.ok("ui.click", json!({"id": "creator.category.text"}));
    d.frames(4);

    let id = "gfxTemplates.item.builtin:title-editorial";
    assert!(d.has(id), "the Editorial title is in the Text library");
    d.ok("ui.click", json!({"id": id}));
    d.ok("ui.click", json!({"id": "gfxTemplates.apply"}));
    d.frames(3);

    let clips = d.clips_named("Title – Editorial");
    assert_eq!(clips.len(), 1, "the Editorial title was placed once");
    let clip = clips[0];
    let graphic = d.exec("graphics.list", json!({"clip": clip}));
    let layers = graphic["layers"].as_array().expect("graphic layers");
    assert_eq!(layers.len(), 3, "eyebrow, headline and subtitle remain independent");
    assert!(layers.iter().any(|layer| layer["text"] == "THE ART OF THE CUT"), "{graphic}");

    d.ok("ui.click", json!({"id": "gfxTemplates.control.title"}));
    d.ok("ui.key", json!({"key": "Cmd+A"}));
    d.ok("ui.type", json!({"text": "NEW HEADLINE"}));
    d.frames(2);
    let edited = d.exec("graphics.list", json!({"clip": clip}));
    assert!(edited["layers"].as_array().unwrap().iter().any(|layer| layer["text"] == "NEW HEADLINE"), "{edited}");
}

/// A newly-added creator sticker uses the same real template pipeline: placement, two editable
/// graphic layers, and a live text control in Essential Graphics ▸ Edit.
#[test]
fn creator_subscribe_sticker_places_and_edits_its_label() {
    let mut d = Driver::demo("creator-subscribe-sticker");
    d.ok("ui.set", json!({"workspace": "Editing"}));
    d.frames(4);
    d.ok("ui.click", json!({"id": "creator.category.stickers"}));
    d.ok("ui.set", json!({"gfxTemplates": {"browser": {"filter": "subscribe"}}}));
    d.frames(4);

    let id = "gfxTemplates.item.builtin:sticker-subscribe";
    assert!(d.has(id), "the Subscribe sticker is in the creator library");
    d.ok("ui.click", json!({"id": id}));
    d.ok("ui.click", json!({"id": "gfxTemplates.apply"}));
    d.frames(3);

    let clips = d.clips_named("Sticker – Subscribe");
    assert_eq!(clips.len(), 1, "the Subscribe sticker was placed once");
    let clip = clips[0];
    let graphic = d.exec("graphics.list", json!({"clip": clip}));
    let layers = graphic["layers"].as_array().expect("graphic layers");
    assert_eq!(layers.len(), 2, "badge and label stay independently editable");
    assert!(layers.iter().any(|layer| layer["text"] == "SUB NOW"), "{graphic}");

    d.ok("ui.click", json!({"id": "gfxTemplates.control.label"}));
    d.ok("ui.key", json!({"key": "Cmd+A"}));
    d.ok("ui.type", json!({"text": "FOLLOW"}));
    d.frames(2);
    let edited = d.exec("graphics.list", json!({"clip": clip}));
    assert!(edited["layers"].as_array().unwrap().iter().any(|layer| layer["text"] == "FOLLOW"), "{edited}");
}

/// #611: installing a file FilmCraft refuses (a ZIP — EffectCraft's template package renamed
/// to .fcgt) from the Browse panel must say why on the status bar, not do nothing.
#[test]
fn install_refused_shows_the_reason_on_the_status_bar() {
    let (mut d, files) = Driver::demo_with_files("install-refused");
    let file = std::env::temp_dir().join(format!("filmcraft-gfx-ui-zip-{}.fcgt", std::process::id()));
    std::fs::write(&file, [0x50u8, 0x4b, 0x03, 0x04]).unwrap();
    d.ok("ui.set", json!({"workspace": "Captions and Graphics"}));
    d.ok("ui.set", json!({"gfxTemplates": {"tab": "browse"}}));
    d.ok("ui.click", json!({"id": "gfxTemplates.install"}));
    files.answer_next(craft::host::Picked::Paths(vec![file.clone()])).unwrap();
    d.frames(3);
    let st = d.ok("ui.inspect", json!({}));
    let _ = std::fs::remove_file(&file);
    let msg = st["ui"]["status"].as_str().unwrap_or_default().to_lowercase();
    assert!(msg.contains("zip archive"), "the refused install left no visible reason: {:?}", st["ui"]["status"]);
}

/// Broadcast lower thirds use the real template pipeline and keep the speaker name editable.
#[test]
fn creator_broadcast_lower_third_places_and_edits_the_speaker_name() {
    let mut d = Driver::demo("creator-broadcast-lower-third");
    d.ok("ui.set", json!({"workspace": "Editing"}));
    d.frames(4);
    d.ok("ui.click", json!({"id": "creator.category.templates"}));
    d.frames(4);

    let id = "gfxTemplates.item.builtin:lower-third-broadcast";
    assert!(d.has(id), "the Broadcast lower third is in the full template library");
    d.ok("ui.click", json!({"id": id}));
    d.ok("ui.click", json!({"id": "gfxTemplates.apply"}));
    d.frames(3);

    let clips = d.clips_named("Lower Third – Broadcast");
    assert_eq!(clips.len(), 1, "the Broadcast lower third was placed once");
    let clip = clips[0];
    let graphic = d.exec("graphics.list", json!({"clip": clip}));
    let layers = graphic["layers"].as_array().expect("graphic layers");
    assert_eq!(layers.len(), 5, "panel, accent, name, role and LIVE tag remain separate");
    assert!(layers.iter().any(|layer| layer["text"] == "Alex Morgan"), "{graphic}");
    assert!(layers.iter().any(|layer| layer["text"] == "LIVE"), "{graphic}");

    d.ok("ui.click", json!({"id": "gfxTemplates.control.name"}));
    d.ok("ui.key", json!({"key": "Cmd+A"}));
    d.ok("ui.type", json!({"text": "JORDAN LEE"}));
    d.frames(2);
    let edited = d.exec("graphics.list", json!({"clip": clip}));
    assert!(edited["layers"].as_array().unwrap().iter().any(|layer| layer["text"] == "JORDAN LEE"), "{edited}");
}
