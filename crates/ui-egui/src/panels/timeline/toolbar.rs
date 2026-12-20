//! The Timeline's toolbar host slot: the Nest member before the framework's buttons, the
//! mapping of the framework buttons' responses to engine commands, and the display settings popover.

use craft::behavior::IconId;
use craft::theme::Variant;
use craft::timeline::ui::stack::TrackSizes;
use craft::timeline::ui::{ThumbnailMode, TimelineToolbar};
use craft::ui::buttons::{Button, IconButton, ToggleButton};
use craft::ui::choice::{Checkbox, Radio, RadioGroup};
use craft::ui::contract::{Bind, PopupKind, Props as _, Show as _, ShowContainer as _};
use craft::ui::display::Divider;
use craft::ui::layout_components::Stack;
use craft::ui::popover::Popover;
use craft::ui::primitives::IconSpec;
use craft::ui::runtime::env::Env;
use craft::ui::value_drag::Slider;
use egui::{Response, Ui};
use serde_json::json;

use crate::FilmcraftApp;
use crate::panels::keyboard::{MAX_TRACK_H, MIN_TRACK_H};
use crate::state::Tool;

/// Opens the existing Add Tracks dialog from the timeline toolbar.
pub(crate) fn add_tracks(ui: &mut Ui, enabled: bool) -> Response {
    IconButton::new(IconSpec::svg(IconId::new("plus"))).label(tl!("Add Tracks")).enabled(enabled).automation_key("timeline.addTracks").show(ui).response
}

/// The complete grouped tool rail opens from the Timeline toolbar, keeping the Creator workspace free of a permanent
/// left-hand Tools column. Its commands remain the same native tool commands and flyouts as the standalone panel.
pub(crate) fn tool_picker(app: &FilmcraftApp, ui: &mut Ui) -> (Response, Option<craft::ui::rails::LastUsed<Tool>>) {
    let open_id = ui.scope_id().with("timeline.toolPicker.open");
    let mut open = ui.data(|data| data.get_temp::<bool>(open_id)).unwrap_or(false);
    let icon = app.ui.tool.icon();
    let opener = IconButton::new(IconSpec::svg(icon))
        .label(crate::i18n::t(app.ui.tool.label()).to_owned())
        .tooltip(tl!("Select Timeline Tool"))
        .popup(PopupKind::Menu)
        .expanded(open)
        .selected(open)
        .automation_key("timeline.toolPicker")
        .show(ui)
        .response;
    if opener.clicked() {
        open = !open;
    }

    let mut last_used = None;
    let _ =
        Popover::new(tl!("Timeline Tools"), Bind::bound(&mut open)).automation_key("timeline.toolPicker.popover").opened_by(&opener).show(ui, |ui, body| {
            let (did_select, remembered) = crate::panels::tools::show_picker(app, ui);
            if let Some(remembered) = remembered {
                last_used = Some(remembered);
            }
            if did_select {
                body.request_close();
            }
        });
    ui.data_mut(|data| data.insert_temp(open_id, open));
    (opener, last_used)
}

/// Undo and Redo follow the engine's availability state.
pub(crate) fn history(ui: &mut Ui, undo: bool, enabled: bool) -> Response {
    let (icon, label, key) = if undo { ("undo", tl!("Undo"), "timeline.undo") } else { ("redo", tl!("Redo"), "timeline.redo") };
    IconButton::new(IconSpec::svg(IconId::new(icon))).label(label).enabled(enabled).automation_key(key).show(ui).response
}

/// A visual separator between track tools and history actions.
pub(crate) fn separator(ui: &mut Ui) {
    Divider::vertical().show(ui);
}

/// Shows the Nest toggle, the toolbar's lead member, lit while sequences edit in as nests. The response
/// goes back through the lead slot to [`after`], which runs the command.
pub(crate) fn nest(ui: &mut Ui, on: bool) -> Response {
    ToggleButton::new(tl!("Insert and overwrite sequences as nests or individual clips"), Bind::given(on))
        .icon(IconSpec::svg(IconId::new("nest")))
        .icon_only()
        .automation_key("timeline.toggle.nest")
        .show(ui)
        .edit
        .response
}

/// A compact Timeline tool toggle. Picking it goes back through the app's real tool command.
pub(crate) fn quick_tool(ui: &mut Ui, tool: Tool, active: bool) -> Response {
    let glyph = match tool {
        Tool::Selection => "selection_arrow",
        Tool::Razor => "razor",
        Tool::Hand => "hand",
        _ => "selection_arrow",
    };
    ToggleButton::new(crate::i18n::t(tool.label()).to_owned(), Bind::given(active))
        .icon(IconSpec::svg(IconId::new(glyph)))
        .icon_only()
        .automation_key(format!("timeline.tool.{tool:?}"))
        .show(ui)
        .edit
        .response
}

/// Maps what the framework's toolbar buttons reported to engine commands. The commands toggle, so no
/// `on` parameter is sent.
pub(crate) fn after(app: &mut FilmcraftApp, ctx: &egui::Context, toolbar: &TimelineToolbar) {
    // The lead slot order is Add Tracks, current Tool Picker, Razor, Hand, Undo, Redo, then Nest.
    if toolbar.lead.first().is_some_and(Response::clicked)
        && let Err(error) = crate::menus::invoke(app, ctx, "sequence.addTracks", json!({}))
    {
        app.ui.status = error;
    }
    for (index, tool) in [(2, Tool::Razor), (3, Tool::Hand)] {
        if toolbar.lead.get(index).is_some_and(Response::clicked)
            && let Err(error) = crate::menus::invoke(app, ctx, tool.command_id(), json!({}))
        {
            app.ui.status = error;
        }
    }
    if toolbar.lead.get(4).is_some_and(Response::clicked)
        && let Err(error) = crate::menus::invoke(app, ctx, "edit.undo", json!({}))
    {
        app.ui.status = error;
    }
    if toolbar.lead.get(5).is_some_and(Response::clicked)
        && let Err(error) = crate::menus::invoke(app, ctx, "edit.redo", json!({}))
    {
        app.ui.status = error;
    }
    if toolbar.lead.get(6).is_some_and(Response::clicked) {
        run(app, "sequence.nestSequences", json!({}));
    }
    if toolbar.snap.value().is_some() {
        run(app, "sequence.snap", json!({}));
    }
    if toolbar.linked_selection.value().is_some() {
        run(app, "sequence.linkedSelection", json!({}));
    }
    // through the menu path, so a marker under the playhead opens instead of stacking
    if toolbar.add_marker.clicked()
        && let Err(e) = crate::menus::invoke(app, ctx, "markers.add", json!({"target": "program"}))
    {
        app.ui.status = e;
    }
}

/// Runs an engine command; a failure goes to the status line.
fn run(app: &mut FilmcraftApp, command: &str, params: serde_json::Value) {
    if let Err(e) = app.session.execute(command, params) {
        app.ui.status = e.to_string();
    }
}

/// The key suffix of a thumbnail mode's radio.
fn mode_key(mode: ThumbnailMode) -> &'static str {
    match mode {
        ThumbnailMode::Head => "head",
        ThumbnailMode::Continuous => "continuous",
        _ => "headAndTail",
    }
}

/// The Timeline display settings popover opened from `opener`: it stays open while options toggle
/// and closes on a click outside or on a track-height action.
pub(crate) fn settings(app: &mut FilmcraftApp, ui: &mut Ui, opener: &Response) {
    let sizes = TrackSizes::of(&Env::of(ui).tokens);
    // `opened_by` hangs the popover from the button but never opens it: the button's click toggles the open flag the
    // popover is bound to, and an outside press, Escape or a track-height action write it false.
    let open_id = egui::Id::unique("timeline.settings.open");
    let mut open = ui.data(|d| d.get_temp::<bool>(open_id)).unwrap_or(false);
    if opener.clicked() {
        open = !open;
    }
    let _ = Popover::new(tl!("Timeline Display Settings"), Bind::bound(&mut open)).opened_by(opener).show(ui, |ui, body| {
        Stack::new().show(ui, |ui, _| {
            Checkbox::new(Bind::bound(&mut app.ui.timeline.show_thumbnails))
                .label(tl!("Show Video Thumbnails"))
                .automation_key("timeline.settings.showThumbnails")
                .show(ui);
            let thumbnails_on = app.ui.timeline.show_thumbnails;
            Stack::new().indent(1).show(ui, |ui, _| {
                RadioGroup::new(tl!("Video Thumbnails"), Bind::bound(&mut app.ui.timeline.thumbnail_mode)).enabled(thumbnails_on).show(ui, |ui, _| {
                    for (mode, label) in
                        [(ThumbnailMode::Head, tl!("Head")), (ThumbnailMode::HeadAndTail, tl!("Head and Tail")), (ThumbnailMode::Continuous, tl!("Continuous"))]
                    {
                        Radio::new(mode).label(label).automation_key(format!("timeline.settings.thumbnails.{}", mode_key(mode))).show(ui);
                    }
                });
            });
            Checkbox::new(Bind::bound(&mut app.ui.timeline.show_waveforms))
                .label(tl!("Show Audio Waveform"))
                .automation_key("timeline.settings.showWaveforms")
                .show(ui);
            Checkbox::new(Bind::bound(&mut app.ui.timeline.show_video_names))
                .label(tl!("Show Video Names"))
                .automation_key("timeline.settings.showVideoNames")
                .show(ui);
            Checkbox::new(Bind::bound(&mut app.ui.timeline.show_audio_names))
                .label(tl!("Show Audio Names"))
                .automation_key("timeline.settings.showAudioNames")
                .show(ui);
            Divider::horizontal().show(ui);
            let mut through = app.session.state.show_through_edits;
            let shown = Checkbox::new(Bind::bound(&mut through)).label(tl!("Show Through Edits")).automation_key("timeline.settings.showThroughEdits").show(ui);
            if shown.value().is_some() {
                run(app, "sequence.showThroughEdits", json!({"on": through}));
            }
            let mut duplicates = app.session.state.show_duplicate_frame_markers;
            let shown = Checkbox::new(Bind::bound(&mut duplicates))
                .label(tl!("Show Duplicate Frame Markers"))
                .automation_key("timeline.settings.showDuplicateFrameMarkers")
                .show(ui);
            if shown.value().is_some() {
                run(app, "sequence.showDuplicateFrameMarkers", json!({"on": duplicates}));
            }
            Divider::horizontal().show(ui);
            // Separate, directly adjustable heights make the Timeline denser without forcing
            // video and audio tracks to use the same size.
            let mut video_height = f64::from(app.ui.timeline.video_track_h);
            Slider::new(Bind::bound(&mut video_height), f64::from(MIN_TRACK_H)..=f64::from(MAX_TRACK_H))
                .label(tl!("Video Track Height"))
                .automation_key("timeline.settings.videoTrackHeight")
                .show(ui);
            app.ui.timeline.video_track_h = video_height as f32;

            let mut audio_height = f64::from(app.ui.timeline.audio_track_h);
            Slider::new(Bind::bound(&mut audio_height), f64::from(MIN_TRACK_H)..=f64::from(MAX_TRACK_H))
                .label(tl!("Audio Track Height"))
                .automation_key("timeline.settings.audioTrackHeight")
                .show(ui);
            app.ui.timeline.audio_track_h = audio_height as f32;

            Divider::horizontal().show(ui);
            // The track-height actions read as plain menu rows, as production's.
            let expand = Button::new(tl!("Expand All Tracks")).variant(Variant::GHOST).automation_key("timeline.settings.expandAll").show(ui);
            if expand.clicks > 0 {
                app.ui.timeline.video_track_h = sizes.video;
                app.ui.timeline.audio_track_h = sizes.video;
                body.request_close();
            }
            let minimize = Button::new(tl!("Minimize All Tracks")).variant(Variant::GHOST).automation_key("timeline.settings.minimizeAll").show(ui);
            if minimize.clicks > 0 {
                app.ui.timeline.video_track_h = sizes.least;
                app.ui.timeline.audio_track_h = sizes.least;
                body.request_close();
            }
        });
    });
    ui.data_mut(|d| d.insert_temp(open_id, open));
}
