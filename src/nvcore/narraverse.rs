use std::io::Result;

use ratatui::{
    DefaultTerminal, Frame,
    crossterm::event::{self, Event, KeyEvent, KeyEventKind},
    layout::{Constraint, Layout},
    style::Stylize,
    widgets::{ListState, Paragraph},
};
use uuid::Uuid;

use crate::{
    editor::{
        artifacteditmodal::{self, ArtifactEditModal, render_artifact_edit},
        artifactpick::{self, render_artifact_pick},
        bindhelp::{self, BindhelpMode, render_bindhelp},
        configeditmodal::{self, ConfigEditModal, render_config_edit_modal},
        delete::{self, DeletionTarget, render_delete_screen},
        entityeditmodal::{self, EntityEditModal, render_entity_edit},
        entitypick::{self, render_entity_pick},
        narrativeeditmodal::{self, NarrativeEditModal, render_narrative_edit_modal},
        narrativepick::{self, render_narrative_pick},
        nveditor::{self, EditorTarget, NarraverseEditor, render_editor},
        verseareapick::{self, render_area_pick},
        verseeditmodal::{self, VerseEdit, render_verse_edit},
        versepick::{self, render_worldpick},
    },
    nvcore::{
        config::NarraverseConfig,
        error::{self, render_error_screen},
        narraversemain::{render_footer, render_header},
        versemanifest::VerseManifest,
    },
};

pub struct Narraverse {
    core: NarraverseCore,
    verses: NarraverseVerses,
    ui_states: NarraverseUIStates,
    pub editor: NarraverseEditor,
}

struct NarraverseCore {
    config: NarraverseConfig,
    state: NarraverseState,
    previous_state: NarraverseState,
}

struct NarraverseVerses {
    manifest: VerseManifest,
}

#[derive(Default)] // no need to customize the defaults so derive default it is
// what the fuck am i talking about
struct NarraverseUIStates {
    list_states: NarraverseListStates,
    modals: NarraverseModals,
    deletion_target: DeletionTarget,
    error_scroll: u16,
    pub error_message: String,
    pub footer_notification: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NarraverseState {
    VersePick,
    VerseEdit,
    VerseAreaPick,
    NarrativePick,
    NarrativeModal,
    EntityPick,
    EntityModal,
    ArtifactPick,
    ArtifactModal,
    ConfigModal,
    Editor,
    VerseDelete,
    BindHelp(BindhelpMode),
    Error,
    Quit,
}

impl Narraverse {
    pub fn run(&mut self, term: &mut DefaultTerminal) -> Result<()> {
        while *self.get_state() != NarraverseState::Quit {
            term.draw(|frame| self.render(frame))?;
            match event::read()? {
                Event::Key(key) if key.kind == KeyEventKind::Press => self.handle_keys(&key),
                Event::Resize(_, _) => {}
                _ => {}
            }
        }
        Ok(())
    }

    fn render(&mut self, frame: &mut Frame) {
        let area = frame.area();
        if area.width < 50 || area.height < 25 {
            let ttst = Paragraph::new(format!(
                "Terminal too small\nRequired 50x25\nCurrent {}x{}",
                area.width, area.height
            ))
            .red()
            .bold();
            frame.render_widget(ttst, area);
            return;
        }
        let main_layout = Layout::vertical([
            Constraint::Length(1),
            Constraint::Fill(1),
            Constraint::Length(1),
        ])
        .split(area.centered_horizontally(Constraint::Max(100)));
        match self.get_state() {
            NarraverseState::VersePick => render_worldpick(self, frame, main_layout[1]),
            NarraverseState::VerseEdit => {
                render_verse_edit(&self.modals_mut().verse_edit_modal, frame, main_layout[1])
            }
            NarraverseState::VerseAreaPick => render_area_pick(self, frame, main_layout[1]),
            NarraverseState::NarrativePick => render_narrative_pick(self, frame, main_layout[1]),
            NarraverseState::NarrativeModal => render_narrative_edit_modal(
                &self.modals_mut().narrative_edit_modal,
                frame,
                main_layout[1],
            ),
            NarraverseState::EntityPick => render_entity_pick(self, frame, main_layout[1]),
            NarraverseState::EntityModal => {
                render_entity_edit(&self.modals_mut().entity_edit_modal, frame, main_layout[1])
            }
            NarraverseState::ArtifactPick => render_artifact_pick(self, frame, main_layout[1]),
            NarraverseState::ArtifactModal => render_artifact_edit(
                &self.modals_mut().artifact_edit_modal,
                frame,
                main_layout[1],
            ),
            NarraverseState::ConfigModal => render_config_edit_modal(
                &self.modals_mut().config_edit_modal,
                frame,
                main_layout[1],
            ),
            NarraverseState::Editor => render_editor(self, frame, main_layout[1]),
            NarraverseState::VerseDelete => render_delete_screen(self, frame, main_layout[1]),
            NarraverseState::BindHelp(mode) => render_bindhelp(self, frame, main_layout[1], *mode),
            NarraverseState::Error => render_error_screen(self, frame, main_layout[1]),
            _ => unreachable!(),
        }
        render_header(self, frame, main_layout[0]);
        if let Some(message) = self.ui_states.footer_notification.clone() {
            frame.render_widget(
                Paragraph::new(message).centered().bold().reversed(),
                main_layout[2],
            );
            self.ui_states.footer_notification = None;
        } else {
            render_footer(self, frame, main_layout[2]);
        }
    }

    fn handle_keys(&mut self, key: &KeyEvent) {
        match self.get_state() {
            NarraverseState::VersePick => versepick::handle_keys(self, key),
            NarraverseState::VerseEdit => verseeditmodal::handle_keys(self, key),
            NarraverseState::VerseAreaPick => verseareapick::handle_keys(self, key),
            NarraverseState::NarrativePick => narrativepick::handle_keys(self, key),
            NarraverseState::NarrativeModal => narrativeeditmodal::handle_keys(self, key),
            NarraverseState::EntityPick => entitypick::handle_keys(self, key),
            NarraverseState::EntityModal => entityeditmodal::handle_keys(self, key),
            NarraverseState::ArtifactPick => artifactpick::handle_keys(self, key),
            NarraverseState::ArtifactModal => artifacteditmodal::handle_keys(self, key),
            NarraverseState::ConfigModal => configeditmodal::handle_keys(self, key),
            NarraverseState::Editor => nveditor::handle_keys(self, key),
            NarraverseState::VerseDelete => delete::handle_keys(self, key),
            NarraverseState::BindHelp(_) => bindhelp::handle_keys(self, key),
            NarraverseState::Error => error::handle_keys(self, key),
            _ => {}
        }
    }

    pub fn send_error(&mut self, message: String) {
        self.ui_states.error_scroll = 0;
        self.ui_states.error_message = message;
        self.set_state(NarraverseState::Error);
    }

    pub fn send_footer_notification(&mut self, message: String) {
        self.ui_states.footer_notification = Some(message);
    }

    pub fn get_config(&self) -> &NarraverseConfig {
        &self.core.config
    }

    pub fn config_mut(&mut self) -> &mut NarraverseConfig {
        &mut self.core.config
    }

    pub fn replace_config(&mut self, config: NarraverseConfig) {
        self.core.config = config;
    }

    pub fn get_state(&self) -> &NarraverseState {
        &self.core.state
    }

    pub fn set_state(&mut self, next: NarraverseState) {
        self.core.previous_state = self.core.state;
        self.core.state = next;
    }

    pub fn set_state_to_previous(&mut self) {
        let current_state = self.core.state;
        self.core.state = self.core.previous_state;
        self.core.previous_state = current_state;
    }

    pub fn get_deletion_target(&self) -> &DeletionTarget {
        &self.ui_states.deletion_target
    }

    pub fn set_deletion_target(&mut self, target: DeletionTarget) {
        self.ui_states.deletion_target = target;
    }

    pub fn get_verse_manifest(&self) -> &VerseManifest {
        &self.verses.manifest
    }

    pub fn verse_manifest_mut(&mut self) -> &mut VerseManifest {
        &mut self.verses.manifest
    }

    pub fn replace_verse_manifest(&mut self, manifest: VerseManifest) {
        self.verses.manifest = manifest;
    }

    pub fn add_editor_buffer(&mut self, target: EditorTarget, uuid: Uuid) -> bool {
        let Self { editor, verses, .. } = self;
        editor.add_buffer(&verses.manifest, target, uuid)
    }

    pub fn modals_mut(&mut self) -> &mut NarraverseModals {
        &mut self.ui_states.modals
    }

    pub fn list_states(&self) -> &NarraverseListStates {
        &self.ui_states.list_states
    }

    pub fn list_states_mut(&mut self) -> &mut NarraverseListStates {
        &mut self.ui_states.list_states
    }

    pub fn get_error(&self) -> String {
        self.ui_states.error_message.clone()
    }

    pub fn error_scroll(&mut self) -> u16 {
        self.ui_states.error_scroll
    }

    pub fn scroll_error_screen(&mut self, up: bool) {
        self.ui_states.error_scroll = if up {
            self.ui_states.error_scroll.saturating_sub(1)
        } else {
            self.ui_states.error_scroll.saturating_add(1)
        };
    }
}

impl Default for Narraverse {
    fn default() -> Self {
        Self {
            core: NarraverseCore::default(),
            verses: NarraverseVerses::default(),
            ui_states: NarraverseUIStates::default(),
            editor: NarraverseEditor::default(),
        }
    }
}

impl Default for NarraverseCore {
    fn default() -> Self {
        Self {
            config: NarraverseConfig::default(),
            state: NarraverseState::VersePick,
            previous_state: NarraverseState::VersePick,
        }
    }
}

impl Default for NarraverseVerses {
    fn default() -> Self {
        Self {
            manifest: VerseManifest::default(),
        }
    }
}

#[derive(Default)]
pub struct NarraverseModals {
    pub verse_edit_modal: VerseEdit,
    pub narrative_edit_modal: NarrativeEditModal,
    pub entity_edit_modal: EntityEditModal,
    pub artifact_edit_modal: ArtifactEditModal,
    pub config_edit_modal: ConfigEditModal,
}

pub struct NarraverseListStates {
    pub verse_pick_liststate: ListState,
    pub verse_area_pick_liststate: ListState,
    pub verse_narrative_pick_liststate: ListState,
    pub verse_entity_pick_liststate: ListState,
    pub verse_artifact_pick_liststate: ListState,
    pub bind_help_liststate: ListState,
}

impl Default for NarraverseListStates {
    fn default() -> Self {
        Self {
            verse_pick_liststate: ListState::default(),
            verse_area_pick_liststate: ListState::default().with_selected(Some(0)),
            verse_narrative_pick_liststate: ListState::default(),
            verse_entity_pick_liststate: ListState::default(),
            verse_artifact_pick_liststate: ListState::default(),
            bind_help_liststate: ListState::default().with_selected(Some(0)),
        }
    }
}
