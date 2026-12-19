//! Information about the selected item and active sequence.

use craft::ui::buttons::Button;
use craft::ui::contract::{CaptionInk, Gap, LabelGap, MemoView, Pad, Props as _, Scroll, Show as _, ShowContainer as _};
use craft::ui::display::{Divider, Elide, Text};
use craft::ui::form::{Field, FieldGroup};
use craft::ui::layout_components::Stack;
use craft::ui::runtime::env::with_env;
use filmcraft_time::format_time;

use crate::FilmcraftApp;

fn line(ui: &mut egui::Ui, label: impl Into<craft::ui::runtime::env::Label>, value: String) {
    Field::new(label).value(value.clone()).show(ui, |ui, _| {
        Text::new(value.clone()).show(ui);
    });
}

fn clip_names(tracks: &[filmcraft_project::Track], at: filmcraft_time::Tick) -> Vec<&str> {
    tracks.iter().map(|track| track.item_at(at).map_or("", |clip| clip.name.as_str())).collect()
}

fn aspect_ratio(width: u32, height: u32) -> String {
    fn gcd(mut a: u32, mut b: u32) -> u32 {
        while b != 0 {
            (a, b) = (b, a % b);
        }
        a.max(1)
    }
    let divisor = gcd(width, height);
    format!("{}:{}", width / divisor, height / divisor)
}

/// Project-level details shown when the Properties inspector has no selected item or active sequence.
/// Values come from the current Session/Project model; absent paths are never guessed.
fn project_details(app: &FilmcraftApp, ui: &mut egui::Ui) -> bool {
    let project = &app.session.project;
    let ingest = &project.settings.ingest;

    Text::new(project.name.clone()).elide(Elide::End).automation_key("info.project.name").show(ui);
    line(ui, tl!("Location"), app.session.path.clone().unwrap_or_else(|| tl!("Not saved yet").into()));
    let status = if app.session.path.is_none() {
        tl!("Not saved")
    } else if app.session.revision == app.session.saved_revision {
        tl!("Saved")
    } else {
        tl!("Unsaved changes")
    };
    line(ui, tl!("Status"), status.into());
    line(ui, tl!("Renderer"), project.settings.renderer.clone());

    let media_handling = if !ingest.enabled {
        tl!("Original media (ingest disabled)")
    } else {
        match ingest.action {
            filmcraft_project::IngestAction::Copy => tl!("Copy media"),
            filmcraft_project::IngestAction::Transcode => tl!("Transcode media"),
            filmcraft_project::IngestAction::CreateProxies => tl!("Create proxies"),
            filmcraft_project::IngestAction::CopyAndCreateProxies => tl!("Copy media and create proxies"),
        }
    };
    line(ui, tl!("Media import"), media_handling.into());
    line(ui, tl!("Display Format"), project.settings.video_display.label().into());
    line(ui, tl!("Audio Display"), if project.settings.audio_display_samples { tl!("Audio Samples") } else { tl!("Milliseconds") }.into());
    line(ui, tl!("Capture Format"), project.settings.capture_format.clone());
    let safe_area = |(horizontal, vertical): (f64, f64)| {
        format!("{horizontal:.0}% {} · {vertical:.0}% {}", tl!("horizontal"), tl!("vertical"))
    };
    line(ui, tl!("Title Safe Area"), safe_area(project.settings.title_safe));
    line(ui, tl!("Action Safe Area"), safe_area(project.settings.action_safe));

    let scratch = filmcraft_engine::project_tools::scratch_paths(&app.session);
    for (key, label) in [
        ("captured", "Captured and Generated"),
        ("videoPreviews", "Video Previews"),
        ("audioPreviews", "Audio Previews"),
        ("autoSave", "Project Auto Save"),
    ] {
        let path = scratch[key]["path"].as_str().unwrap_or_default().to_owned();
        line(ui, crate::i18n::t(label).to_owned(), path);
    }

    if ingest.enabled {
        let destination = ingest.destination.clone().unwrap_or_else(|| tl!("Default media-relative destination").into());
        line(ui, tl!("Destination"), destination);
        if !ingest.preset.is_empty() {
            line(ui, tl!("Ingest preset"), ingest.preset.clone());
        }
    }

    let modify = ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        Button::new(tl!("Modify")).automation_key("info.project.modify").show(ui).clicked()
    }).inner;
    modify
}

/// Shows the selected item's metadata, sequence and UI statistics.
pub fn show(app: &mut FilmcraftApp, ui: &mut egui::Ui) {
    let target = super::metadata::target(app);
    let item = target.and_then(|id| app.session.project.item(id));
    // A subclip has no media of its own: its rows describe the media its chain of subclips ends in, as the Metadata
    // panel's do. Its Duration reads at that media's rate too; a subclip item's own rate is the default.
    let media = target.and_then(|id| app.session.project.resolve_media(id)).map(|(_, media, _)| media);
    let rate = target.map(|id| app.session.project.item_rate(id)).unwrap_or_default();
    let sequence = app.session.active_sequence();
    let mut open_project_settings = false;
    Stack::new().fill().pad(Pad::Regular).scroll(Scroll::vertical()).show(ui, |ui, _| {
        // One group holds every block, so their captions share one column, and the values stand in a column of their
        // own apart from the names, as a property list's. Production's captions stood back from the values in a quieter
        // ink, and its lines stood closer than a form's.
        with_env(
            ui,
            |overrides| {
                overrides.values.set(LabelGap::Section);
                overrides.values.set(CaptionInk::Faint);
            },
            |ui| {
                let project_only = item.is_none() && sequence.is_none();
                let heading = if project_only { tl!("Details") } else { tl!("Info") };
                FieldGroup::new(heading).gap(Gap::Row).show(ui, |ui, _| {
                    if project_only {
                        open_project_settings |= project_details(app, ui);
                        Text::new(tl!("No sequence is open")).shade(craft::ui::display::Shade::Faint).show(ui);
                    }
                    // These optional captions share the track rows' label column. Its width
                    // can change even when the playhead and all track names stay put.
                    let (mut has_video, mut has_dolby, mut has_audio) = (false, false, false);
                    if let Some(item) = item {
                        Text::new(item.name.clone()).elide(Elide::End).automation_key("info.item").show(ui);
                        line(ui, tl!("Type"), crate::i18n::t(item.type_label()).to_owned());
                        if let Some(media) = media {
                            if let Some(video) = &media.info.video {
                                has_video = true;
                                line(
                                    ui,
                                    tl!("Video"),
                                    format!(
                                        "{} fps, {} x {} ({:.4})",
                                        video.frame_rate.label(),
                                        video.width,
                                        video.height,
                                        video.par.0 as f32 / video.par.1 as f32
                                    ),
                                );
                                line(ui, tl!("Codec"), video.codec.clone());
                                if let Some(dv) = &video.dolby_vision {
                                    has_dolby = true;
                                    line(ui, crate::i18n::t(filmcraft_engine::dolby_vision::CAPTION), dv.label(|base| crate::i18n::t(base).to_owned()));
                                }
                            }
                            if let Some(audio) = media.info.audio() {
                                has_audio = true;
                                line(ui, tl!("Audio"), format!("{} Hz - {} ch - {}", audio.sample_rate, audio.channels, audio.codec));
                            }
                        }
                        // counted as the media counts its timecode, drop-frame when it does, as the Metadata panel's Media Duration
                        let df = media.is_some_and(|m| m.info.drop_frame_timecode);
                        line(ui, tl!("Duration"), format_time(item.duration(), rate, df, super::time_display::current(app), 48000));
                    }
                    if let Some(seq) = sequence {
                        if item.is_some() {
                            Divider::horizontal().show(ui);
                        }
                        let name =
                            app.session.state.active_sequence.and_then(|id| app.session.project.item(id)).map(|item| item.name.clone()).unwrap_or_default();
                        Text::new(name).elide(Elide::End).automation_key("info.sequence").show(ui);
                        line(
                            ui,
                            tl!("Settings"),
                            format!(
                                "{}x{} · {} fps · {} Hz",
                                seq.settings.width,
                                seq.settings.height,
                                seq.settings.frame_rate.label(),
                                seq.settings.sample_rate
                            ),
                        );
                        line(ui, tl!("Aspect Ratio"), aspect_ratio(seq.settings.width, seq.settings.height));
                        let at = app.session.playhead();
                        line(ui, tl!("Playhead"), format_time(at, seq.settings.frame_rate, seq.settings.drop_frame, seq.settings.display, 48000));
                        // Keep the timecode and performance counters live. Replay only unchanged track rows.
                        // Using the displayed names also catches renames with the playhead parked.
                        let captions = (item.is_some(), has_video, has_dolby, has_audio);
                        let rows = (clip_names(&seq.video_tracks, at), clip_names(&seq.audio_tracks, at), crate::i18n::generation(), captions);
                        let _ = MemoView::new("info.tracks", rows, |(video, audio, _, _), ui| {
                            for (i, name) in video.iter().enumerate().rev() {
                                line(ui, tlf!("Video {n}", n = i + 1), (*name).to_owned());
                            }
                            for (i, name) in audio.iter().enumerate() {
                                line(ui, tlf!("Audio {n}", n = i + 1), (*name).to_owned());
                            }
                        })
                        .shown_out_of_view()
                        .show(ui);
                    }
                    Divider::horizontal().show(ui);
                    let (fps, queued) = app.holds.perf.unwrap_or((app.fps, app.frames.queue_len()));
                    line(ui, tl!("UI"), tlf!("{fps} fps · {n} frames queued", fps = format!("{fps:.0}"), n = queued));
                });
            },
        );
    });
    if open_project_settings {
        let ctx = ui.ctx().clone();
        if let Err(error) = crate::panels::project_settings::open(app, &ctx, "file.projectSettings.general") {
            app.ui.status = error;
        }
    }
}
