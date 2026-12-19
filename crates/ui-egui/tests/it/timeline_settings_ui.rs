//! The Timeline toolbar's display popover keeps option toggles together and applies track sizing to both kinds.

use crate::support::{Drive, Launch, driver};

driver! {
    Driver;
    fn after_ok(&mut self) {
        self.frames(2);
    }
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
    assert!(
        d.has("timeline.settings.showVideoNames"),
        "changing an option keeps the display popover open"
    );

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
