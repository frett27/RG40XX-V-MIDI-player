//! What the buttons do. The display only shows the [`View`].

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, RecvTimeoutError};

use lang::Lang;

use crate::buttons::Button;
use crate::files::{self, Entry};
use crate::texts::texts;
use crate::volume::{self, Link};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Help,
    Files,
}

#[derive(Clone, Debug)]
pub enum Event {
    Button(Button, bool),
    Quit,
}

#[derive(Clone, Debug)]
pub struct View {
    pub lang: Lang,
    pub screen: Screen,
    pub link: Link,
    pub local: bool,
    pub free_mb: Option<u64>,
    pub folder_name: String,
    pub files: Vec<Entry>,
    pub cursor: usize,
    pub confirm_delete: bool,
    pub confirm_restart: bool,
    pub error: Option<String>,
}

pub struct App {
    lang: Lang,
    root: PathBuf,
    folder: PathBuf,
    screen: Screen,
    files: Vec<Entry>,
    cursor: usize,
    confirm_delete: bool,
    confirm_restart: bool,
    error: Option<String>,
    console: bool,
    last_link: Link,
}

impl App {
    pub fn new(root: PathBuf, console: bool) -> Self {
        let files = files::list(&root);
        // Chosen in the settings of `player`.
        let lang = if console {
            let settings = std::fs::read_to_string(lang::SETTINGS_FILE);
            Lang::from_settings(&settings.unwrap_or_default())
        } else {
            Lang::default()
        };
        Self {
            lang,
            folder: root.clone(),
            root,
            screen: Screen::Help,
            files,
            cursor: 0,
            confirm_delete: false,
            confirm_restart: false,
            error: None,
            console,
            last_link: if console {
                volume::link()
            } else {
                Link::Waiting
            },
        }
    }

    pub fn run(mut self, events: &Receiver<Event>, mut show: impl FnMut(View)) {
        show(self.view());
        loop {
            match events.recv_timeout(volume::wait_step()) {
                Ok(Event::Quit) | Err(RecvTimeoutError::Disconnected) => break,
                Ok(Event::Button(button, true)) => {
                    if self.press(button) {
                        break;
                    }
                    show(self.view());
                }
                Ok(Event::Button(_, false)) => {}
                Err(RecvTimeoutError::Timeout) => {
                    if self.refresh_link() {
                        show(self.view());
                    }
                }
            }
        }
        if self.console {
            let _ = volume::stop_gadget();
            let _ = volume::remount_local();
        }
    }

    fn view(&self) -> View {
        let relative = self
            .folder
            .strip_prefix(&self.root)
            .unwrap_or(self.folder.as_path());
        View {
            lang: self.lang,
            screen: self.screen,
            link: if self.console {
                volume::link()
            } else {
                Link::Waiting
            },
            local: !self.console || volume::mounted(),
            free_mb: if self.console {
                volume::free_mb()
            } else {
                None
            },
            folder_name: relative.to_string_lossy().into_owned(),
            files: self.files.clone(),
            cursor: self.cursor,
            confirm_delete: self.confirm_delete,
            confirm_restart: self.confirm_restart,
            error: self.error.clone(),
        }
    }

    /// True to leave the application, after a restart request.
    fn press(&mut self, button: Button) -> bool {
        self.error = None;
        if self.confirm_restart {
            match button {
                Button::A => {
                    if self.console {
                        if let Err(error) = volume::reboot() {
                            self.error = Some(error.to_string());
                            self.confirm_restart = false;
                            return false;
                        }
                    }
                    return true;
                }
                Button::B | Button::Start => self.confirm_restart = false,
                _ => {}
            }
            return false;
        }
        if self.confirm_delete {
            match button {
                Button::A => self.delete_selected(),
                Button::B => self.confirm_delete = false,
                _ => {}
            }
            return false;
        }
        match button {
            Button::L1 | Button::R1 => {
                self.screen = match self.screen {
                    Screen::Help => Screen::Files,
                    Screen::Files => Screen::Help,
                };
                if self.screen == Screen::Files {
                    self.reload();
                }
            }
            Button::Start => self.confirm_restart = true,
            Button::Up if self.screen == Screen::Files => {
                self.cursor = self.cursor.saturating_sub(1);
            }
            Button::Down if self.screen == Screen::Files => {
                if self.cursor + 1 < self.files.len() {
                    self.cursor += 1;
                }
            }
            Button::A if self.screen == Screen::Files => self.open_selected(),
            Button::B if self.screen == Screen::Files => self.go_up(),
            Button::X | Button::Menu if self.screen == Screen::Files => {
                if self.can_edit() && !self.files.is_empty() {
                    self.confirm_delete = true;
                } else if !self.can_edit() {
                    self.error = Some(texts(self.lang).eject_first.into());
                }
            }
            _ => {}
        }
        false
    }

    fn refresh_link(&mut self) -> bool {
        if !self.console {
            return false;
        }
        let link = volume::link();
        if !volume::waits_for_vbus() {
            let attached = volume::computer_attached();
            if attached == (self.last_link == Link::Connected) && link == self.last_link {
                return false;
            }
            self.last_link = if attached {
                Link::Connected
            } else {
                Link::Waiting
            };
            if attached {
                let _ = volume::release_local();
            } else if let Err(error) = volume::remount_local() {
                self.error = Some(error.to_string());
            }
            self.reload();
            return true;
        }
        if link == self.last_link {
            return false;
        }
        self.last_link = link;
        match link {
            Link::Connected => {
                let _ = volume::release_local();
                if let Err(error) = volume::start_gadget() {
                    self.error = Some(error.to_string());
                }
            }
            Link::Waiting => {
                let _ = volume::stop_gadget();
                if let Err(error) = volume::remount_local() {
                    self.error = Some(error.to_string());
                }
            }
        }
        self.reload();
        true
    }

    fn can_edit(&self) -> bool {
        !self.console || (volume::link() == Link::Waiting && volume::mounted())
    }

    fn reload(&mut self) {
        if self.console && !volume::mounted() {
            self.files.clear();
            self.cursor = 0;
            return;
        }
        self.files = files::list(&self.folder);
        if self.cursor >= self.files.len() {
            self.cursor = self.files.len().saturating_sub(1);
        }
    }

    fn open_selected(&mut self) {
        let Some(entry) = self.files.get(self.cursor) else {
            return;
        };
        if !entry.is_folder {
            return;
        }
        if self.console && !volume::mounted() {
            self.error = Some(texts(self.lang).unplug_first.into());
            return;
        }
        self.folder = entry.path.clone();
        self.cursor = 0;
        self.reload();
    }

    fn go_up(&mut self) {
        if self.folder == self.root {
            return;
        }
        if let Some(parent) = self.folder.parent() {
            self.folder = parent.to_path_buf();
            self.cursor = 0;
            self.reload();
        }
    }

    fn delete_selected(&mut self) {
        self.confirm_delete = false;
        if !self.can_edit() {
            self.error = Some(texts(self.lang).eject_first.into());
            return;
        }
        let Some(entry) = self.files.get(self.cursor).cloned() else {
            return;
        };
        let result = if entry.is_folder {
            if files::is_empty_folder(&entry.path) {
                std::fs::remove_dir(&entry.path)
            } else {
                self.error = Some(texts(self.lang).not_empty.into());
                return;
            }
        } else {
            std::fs::remove_file(&entry.path)
        };
        if let Err(error) = result {
            self.error = Some(error.to_string());
        }
        self.reload();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files_open_and_go_back() {
        let root = std::env::temp_dir().join(format!("usbdisk-app-{}", std::process::id()));
        std::fs::create_dir_all(root.join("Bach")).unwrap();
        std::fs::write(root.join("Bach").join("air.mid"), "").unwrap();
        let mut app = App::new(root.clone(), false);
        app.screen = Screen::Files;
        app.reload();
        assert_eq!(app.files[0].name, "Bach");
        app.press(Button::A);
        assert_eq!(app.files[0].name, "air");
        app.press(Button::B);
        assert_eq!(app.folder, root);
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn start_asks_before_restart() {
        let root = std::env::temp_dir().join(format!("usbdisk-restart-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let mut app = App::new(root.clone(), false);
        assert!(!app.press(Button::Start));
        assert!(app.confirm_restart);
        assert!(app.press(Button::A));
        std::fs::remove_dir_all(&root).unwrap();
    }
}
