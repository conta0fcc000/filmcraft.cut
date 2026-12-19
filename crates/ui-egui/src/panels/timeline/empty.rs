//! The Timeline's empty state: shown while no sequence is open. It presents a low-emphasis
//! drop target and accepts project items and files from the operating system.

use craft::ui::runtime::drag::{DropZone, OsFiles, zone_target};
use egui::{Rect, Ui, UiBuilder, pos2, vec2};

use super::drops::{self, EmptyDrop};
use crate::FilmcraftApp;
use crate::drag::DragPayload;

/// Shows a CapCut-style empty drop lane and registers the original project-item and OS-file drop zones.
pub(crate) fn show(app: &mut FilmcraftApp, ui: &mut Ui) {
    let room = ui.available_rect_before_wrap();
    let lane_left = (room.left() + 48.0).min(room.right());
    let lane_right = (room.right() - 8.0).max(lane_left);
    let lane = Rect::from_min_max(
        pos2(lane_left, (room.center().y - 36.0).max(room.top())),
        pos2(lane_right, (room.center().y + 36.0).min(room.bottom())),
    );

    let mut prompt = ui.new_child(UiBuilder::new().max_rect(lane).id_salt("timeline-empty-drop-prompt"));
    prompt.set_clip_rect(lane.intersect(ui.clip_rect()));
    let edge = ui.visuals().widgets.noninteractive.bg_stroke;
    prompt.painter().rect_stroke(lane, egui::CornerRadius::same(4), edge, egui::StrokeKind::Inside);
    prompt.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
        ui.add_space(18.0);
        ui.label(egui::RichText::new("▣").weak());
        ui.add_space(10.0);
        ui.label(egui::RichText::new(tl!("Drop media here to create sequence.").to_string()).weak());
    });

    // The zones are named every pass the body shows, so a drop released over it always has a target.
    let owner = ui.scope_id().with("timeline-empty-drops");
    let zone = || DropZone::new(ui.layer_id(), room);
    let target = drops::empty_rule(room, app.session.prefs.timeline.drop_import_to_timeline);
    let items: Option<EmptyDrop> = zone_target::<DragPayload, _>(ui, owner.with("items"), zone(), &target);
    let files: Option<EmptyDrop> = zone_target::<OsFiles, _>(ui, owner.with("files"), zone(), &target);
    if let Some(drop) = items.or(files) {
        drops::empty_apply(app, ui.ctx(), drop);
    }
    ui.allocate_rect(room, egui::Sense::hover());
}
