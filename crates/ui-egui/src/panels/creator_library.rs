//! CapCut-inspired category navigation embedded in the left creator-library panel group.
//! Each category still selects FilmCraft's existing native panel; no editing engine is duplicated.

use crate::dock::PanelKind;
use crate::state::{CreatorCategory, Mode};
use crate::FilmcraftApp;

use egui::{pos2, vec2, Rect, UiBuilder};

const NAV_HEIGHT: f32 = 50.0;
const BUTTON_WIDTH: f32 = 53.0;
const BUTTON_HEIGHT: f32 = 46.0;

impl CreatorCategory {
    fn label(self) -> String {
        match self {
            Self::Media => tl!("Media").to_string(),
            Self::Audio => tl!("Audio").to_string(),
            Self::Text => tl!("Text").to_string(),
            Self::Stickers => tl!("Stickers").to_string(),
            Self::Effects => tl!("Effects").to_string(),
            Self::Transitions => tl!("Transitions").to_string(),
            Self::Captions => tl!("Captions").to_string(),
            Self::Filters => tl!("Filters").to_string(),
            Self::Adjustments => tl!("Adjustments").to_string(),
            Self::Templates => tl!("Templates").to_string(),
        }
    }

    fn glyph(self) -> &'static str {
        match self {
            Self::Media => "▣",
            Self::Audio => "♫",
            Self::Text => "T",
            Self::Stickers => "✿",
            Self::Effects => "✧",
            Self::Transitions => "⇄",
            Self::Captions => "CC",
            Self::Filters => "◐",
            Self::Adjustments => "◑",
            Self::Templates => "▤",
        }
    }

    fn panel(self) -> PanelKind {
        match self {
            Self::Media => PanelKind::Project,
            Self::Audio => PanelKind::EssentialSound,
            Self::Text => PanelKind::EssentialGraphics,
            Self::Captions => PanelKind::Text,
            Self::Stickers | Self::Templates => PanelKind::EssentialGraphics,
            Self::Effects | Self::Transitions | Self::Filters => PanelKind::Effects,
            Self::Adjustments => PanelKind::LumetriColor,
        }
    }

    const ALL: [Self; 10] = [
        Self::Media,
        Self::Audio,
        Self::Text,
        Self::Stickers,
        Self::Effects,
        Self::Transitions,
        Self::Captions,
        Self::Filters,
        Self::Adjustments,
        Self::Templates,
    ];
}

pub(crate) fn is_library_panel(app: &FilmcraftApp, panel: PanelKind) -> bool {
    app.ui.mode == Mode::Edit
        && app.ui.workspace == "Editing"
        && matches!(
            panel,
            PanelKind::Project
                | PanelKind::MediaBrowser
                | PanelKind::Libraries
                | PanelKind::EssentialSound
                | PanelKind::AudioTrackMixer
                | PanelKind::AudioClipMixer
                | PanelKind::Text
                | PanelKind::Script
                | PanelKind::TextToSpeech
                | PanelKind::EssentialGraphics
                | PanelKind::Effects
                | PanelKind::Markers
                | PanelKind::History
                | PanelKind::LumetriColor
                | PanelKind::LumetriScopes
        )
}

fn category_for_panel(app: &FilmcraftApp, panel: PanelKind) -> Option<CreatorCategory> {
    use CreatorCategory::*;

    match panel {
        PanelKind::Project | PanelKind::MediaBrowser | PanelKind::Libraries | PanelKind::Markers | PanelKind::History => Some(Media),
        PanelKind::EssentialSound | PanelKind::AudioTrackMixer | PanelKind::AudioClipMixer => Some(Audio),
        PanelKind::EssentialGraphics => match app.ui.gfx_templates.category.as_str() {
            "Titles" => Some(Text),
            "Stickers" => Some(Stickers),
            _ => Some(Templates),
        },
        PanelKind::Effects => {
            let filters = app.ui.lumetri_grid_folder.is_some()
                || app.ui.expanded_fx.iter().any(|folder| folder == filmcraft_project::vtransition::COLOR_PRESETS_FOLDER_KEY);
            if filters {
                Some(Filters)
            } else if app.ui.expanded_fx.iter().any(|folder| folder.starts_with("Video Transitions")) {
                Some(Transitions)
            } else {
                Some(Effects)
            }
        }
        PanelKind::Text | PanelKind::Script | PanelKind::TextToSpeech => Some(Captions),
        PanelKind::LumetriColor | PanelKind::LumetriScopes => Some(Adjustments),
        _ => None,
    }
}

fn choose_category(app: &mut FilmcraftApp, category: CreatorCategory) {
    use CreatorCategory::*;

    app.ui.creator_category = category;
    match category {
        Media => {
            app.ui.lumetri_grid_folder = None;
        }
        Audio => {
            app.ui.essential_sound_tab = "Browse".into();
            app.ui.lumetri_grid_folder = None;
        }
        Text => {
            app.ui.gfx_templates.tab = "browse".into();
            app.ui.gfx_templates.category = "Titles".into();
            app.ui.lumetri_grid_folder = None;
        }
        Stickers => {
            app.ui.gfx_templates.tab = "browse".into();
            app.ui.gfx_templates.category = "Stickers".into();
            app.ui.lumetri_grid_folder = None;
        }
        Effects => {
            app.ui.effects_search.clear();
            app.ui.expanded_fx = vec!["Video Effects".into()];
            app.ui.lumetri_grid_folder = None;
        }
        Transitions => {
            app.ui.effects_search.clear();
            app.ui.expanded_fx = vec!["Video Transitions".into(), "Video Transitions/Dissolve".into()];
            app.ui.lumetri_grid_folder = None;
        }
        Captions => {
            app.ui.text_tab = "Captions".into();
            app.ui.lumetri_grid_folder = None;
        }
        Filters => {
            app.ui.effects_search.clear();
            let folder = filmcraft_project::vtransition::COLOR_PRESETS_FOLDER_KEY;
            let first = filmcraft_render::lumetri_presets::FOLDERS[0];
            app.ui.expanded_fx = vec![folder.into(), format!("{folder}/{first}")];
            app.ui.lumetri_grid_folder = Some(first.into());
        }
        Adjustments => {
            app.ui.lumetri_grid_folder = None;
        }
        Templates => {
            app.ui.gfx_templates.tab = "browse".into();
            app.ui.gfx_templates.category.clear();
            app.ui.lumetri_grid_folder = None;
        }
    }
    app.show_panel(category.panel());
}

/// Draw the category strip in the left library body, then keep the selected native panel below it.
pub(crate) fn show(app: &mut FilmcraftApp, ui: &mut egui::Ui, panel: PanelKind, rect: Rect) {
    if let Some(category) = category_for_panel(app, panel) {
        app.ui.creator_category = category;
    }

    let nav_height = NAV_HEIGHT.min(rect.height());
    let nav_rect = Rect::from_min_size(rect.min, vec2(rect.width(), nav_height));
    let content_rect = Rect::from_min_max(pos2(rect.left(), nav_rect.bottom()), rect.max);

    let mut nav = ui.new_child(UiBuilder::new().max_rect(nav_rect).id_salt("creator-library-category-strip"));
    nav.set_clip_rect(nav_rect.intersect(ui.clip_rect()));
    nav.spacing_mut().item_spacing = vec2(2.0, 0.0);

    let active = app.ui.creator_category;
    let mut chosen = None;
    egui::ScrollArea::horizontal()
        .id_salt("creator-library-category-scroll")
        .auto_shrink([false, false])
        .max_height(NAV_HEIGHT)
        .show(&mut nav, |ui| {
            ui.horizontal(|ui| {
                for category in CreatorCategory::ALL {
                    let title = format!("{}\\n{}", category.glyph(), category.label());
                    let button = egui::Button::new(egui::RichText::new(title).size(9.5)).selected(active == category);
                    if ui.add_sized(vec2(BUTTON_WIDTH, BUTTON_HEIGHT), button).on_hover_text(category.label()).clicked() {
                        chosen = Some(category);
                    }
                }
            });
        });

    nav.painter().line_segment(
        [nav_rect.left_bottom(), nav_rect.right_bottom()],
        ui.visuals().widgets.noninteractive.bg_stroke,
    );

    if let Some(category) = chosen {
        choose_category(app, category);
    }

    let mut content = ui.new_child(UiBuilder::new().max_rect(content_rect).id_salt(("creator-library-content", panel.id())));
    content.set_clip_rect(content_rect.intersect(ui.clip_rect()));
    super::show_native(app, &mut content, panel, content_rect);
}

#[cfg(test)]
mod tests {
    use super::*;
    use CreatorCategory::*;

    #[test]
    fn every_creator_category_routes_to_an_existing_native_panel() {
        for category in CreatorCategory::ALL {
            assert!(PanelKind::ALL.contains(&category.panel()), "{category:?}");
        }
        assert_eq!(Media.panel(), PanelKind::Project);
        assert_eq!(Audio.panel(), PanelKind::EssentialSound);
        assert_eq!(Text.panel(), PanelKind::EssentialGraphics);
        assert_eq!(Stickers.panel(), PanelKind::EssentialGraphics);
        assert_eq!(Effects.panel(), PanelKind::Effects);
        assert_eq!(Transitions.panel(), PanelKind::Effects);
        assert_eq!(Captions.panel(), PanelKind::Text);
        assert_eq!(Filters.panel(), PanelKind::Effects);
        assert_eq!(Adjustments.panel(), PanelKind::LumetriColor);
    }
}
