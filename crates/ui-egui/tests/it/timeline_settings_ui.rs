//! The Timeline toolbar's display popover keeps option toggles together and applies track sizing to both kinds.

use crate::support::{Drive, Launch, driver};
use serde_json::json;

driver! {
    Driver;
    fn after_ok(&mut self) {
        self.frames(2);
    }
}

#[test]
fn video_and_audio_track_heights_can_be_adjusted_independently() {
    let mut d = Driver::demo();
    let before = (d.app().ui.timeline.video_track_h, d.app().ui.timeline.audio_track_h);

    d.click("timeline.toggle.settings");
    assert!(d.has("timeline.settings.videoTrackHeight"));
    assert!(d.has("timeline.settings.audioTrackHeight"));

    let elements = d.ok("ui.elements", json!({"prefix": "timeline.settings.videoTrackHeight"}));
    let rect = elements
        .as_array()
        .unwrap()
        .iter()
        .find(|element| element["id"] == "timeline.settings.videoTrackHeight")
        .expect("video track height slider")
        ["rect"]
        .as_array()
        .expect("slider rectangle");
    let x = rect[0].as_f64().unwrap();
    let y = rect[1].as_f64().unwrap();
    let width = rect[2].as_f64().unwrap();
    let height = rect[3].as_f64().unwrap();
    d.ok(
        "ui.drag",
        json!({
            "from": {"x": x + width * 0.35, "y": y + height * 0.8},
            "to": {"x": x + width * 0.8, "y": y + height * 0.8},
            "steps": 8
        }),
    );
    d.frames(2);

    let after = (d.app().ui.timeline.video_track_h, d.app().ui.timeline.audio_track_h);
    assert!(after.0 > before.0, "video height increases through its slider: {after:?} vs {before:?}");
    assert_eq!(after.1, before.1, "changing video height does not change audio height");
    assert!(d.has("timeline.settings.audioTrackHeight"), "the popover remains open for a second adjustment");
}

#[test]
fn display_settings_keep_toggles_open_and_expand_or_minimize_both_track_kinds() {
    let mut d = Driver::demo();
    let waveforms_before = d.app().ui.timeline.show_waveforms;
    let video_names_before = d.app().ui.timeline.show_video_names;

    d.click("timeline.toggle.settings");
    assert!(d.has("timeline.settings.showWaveforms"));
    d.click("timeline.settings.showWaveforms");
    assert_eq!(d.app().ui.timeline.show_waveforms, !waveforms_before);
    assert!(d.has("timeline.settings.showVideoNames"), "changing an option keeps the display popover open");

    d.click("timeline.settings.showVideoNames");
    assert_eq!(d.app().ui.timeline.show_video_names, !video_names_before);
    assert!(d.has("timeline.settings.minimizeAll"));

    d.click("timeline.settings.minimizeAll");
    let minimized = (d.app().ui.timeline.video_track_h, d.app().ui.timeline.audio_track_h);
    assert!(!d.has("timeline.settings.expandAll"), "a track-height action closes the popover");

    d.click("timeline.toggle.settings");
    assert!(d.has("timeline.settings.expandAll"));
    d.click("timeline.settings.expandAll");
    let expanded = (d.app().ui.timeline.video_track_h, d.app().ui.timeline.audio_track_h);

    assert!(expanded.0 > minimized.0, "video tracks expand: {expanded:?} vs {minimized:?}");
    assert!(expanded.1 > minimized.1, "audio tracks expand: {expanded:?} vs {minimized:?}");
    assert_eq!(expanded.0, expanded.1, "Expand All applies to both track kinds");
}
