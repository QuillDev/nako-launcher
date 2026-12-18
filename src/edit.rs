use super::{Home, TOOLS};
use rune::{
    Align, Color, Curve, Easing, El, Icon, Key, KeyEvent, Side, TextStyle, Tx, col, row, text,
};
use std::time::{Duration, Instant};

const HOLD: Duration = Duration::from_millis(500);

#[derive(Clone, Copy, PartialEq)]
enum Action {
    Move,
    AppInfo,
    Unpin,
    Uninstall,
}

pub struct Edit {
    original: usize,
    action: Action,
}

impl Home {
    pub fn poll_hold(&mut self, _: f64, tx: &mut Tx) -> bool {
        let Some(start) = self.pressed else {
            return false;
        };
        let elapsed = start.elapsed();
        if elapsed < HOLD {
            tx.wake_after(HOLD - elapsed);
            return false;
        }
        self.pick_up();
        true
    }

    fn pick_up(&mut self) {
        self.pressed = None;
        self.edit = Some(Edit {
            original: self.selected - TOOLS.len(),
            action: Action::Move,
        });
    }

    pub fn release(&mut self, event: &KeyEvent, tx: &mut Tx) -> bool {
        if event.key != Key::Enter || self.pressed.is_none() {
            return false;
        }
        if !self.poll_hold(0., tx) {
            self.pressed = None;
            #[cfg(target_os = "android")]
            super::android::launch(self.selected);
        }
        true
    }

    pub fn key(&mut self, event: &KeyEvent, tx: &mut Tx) -> bool {
        let Some(edit) = &mut self.edit else {
            if event.key != Key::Enter {
                self.pressed = None;
                return false;
            }
            if self.selected < TOOLS.len() {
                return false;
            }
            // Android sends its first repeat at the system long-press threshold.
            // Remotes without repeats use the timer instead.
            if tx.key_repeat() {
                if self.pressed.is_some() {
                    self.pick_up();
                }
            } else {
                self.pressed = Some(Instant::now());
                tx.wake_after(HOLD);
            }
            return true;
        };
        let index = self.selected - TOOLS.len();
        let pin = &self.pins[index];
        match event.key {
            Key::Left | Key::Right => {
                edit.action = Action::Move;
                let next = if event.key == Key::Left {
                    index.saturating_sub(1)
                } else {
                    (index + 1).min(self.pins.len() - 1)
                };
                self.move_pin(next, tx);
            }
            Key::Down => {
                edit.action = match edit.action {
                    Action::Move => Action::AppInfo,
                    Action::AppInfo => Action::Unpin,
                    _ if pin.removable => Action::Uninstall,
                    _ => Action::Unpin,
                }
            }
            Key::Up => {
                edit.action = match edit.action {
                    Action::Uninstall => Action::Unpin,
                    Action::Unpin => Action::AppInfo,
                    _ => Action::Move,
                }
            }
            Key::Escape => {
                let original = edit.original;
                self.edit = None;
                self.move_pin(original, tx);
            }
            Key::Enter if !tx.key_repeat() => {
                let action = edit.action;
                let original = edit.original;
                self.edit = None;
                match action {
                    Action::Move => {
                        #[cfg(target_os = "android")]
                        super::android::save(&self.pins);
                    }
                    Action::Unpin => {
                        self.pins.remove(index);
                        #[cfg(target_os = "android")]
                        super::android::save(&self.pins);
                        self.selected = if self.pins.is_empty() {
                            2
                        } else {
                            TOOLS.len() + original.min(self.pins.len() - 1)
                        };
                        tx.focus(self.tile_key(self.selected), true);
                    }
                    Action::AppInfo => {
                        #[cfg(target_os = "android")]
                        super::android::app_info(&pin.pkg);
                        self.move_pin(original, tx);
                    }
                    Action::Uninstall => {
                        #[cfg(target_os = "android")]
                        super::android::uninstall(&pin.pkg);
                        self.move_pin(original, tx);
                    }
                }
            }
            _ => {}
        }
        true
    }

    fn move_pin(&mut self, next: usize, tx: &mut Tx) {
        let index = self.selected - TOOLS.len();
        if next == index {
            return;
        }
        let pin = self.pins.remove(index);
        self.pins.insert(next, pin);
        self.selected = TOOLS.len() + next;
        tx.animated();
        tx.motion_curve(Curve::tween(0.20, Easing::EASE_IN_OUT));
        tx.scroll_into_view(self.tile_key(self.selected));
    }

    pub fn menu(&self) -> Option<El> {
        let edit = self.edit.as_ref()?;
        let pin = &self.pins[self.selected - TOOLS.len()];
        let option = |action, label, symbol: &'static Icon| {
            let selected = edit.action == action;
            let ink = Color::srgb(if selected {
                0x100e15
            } else if action == Action::Uninstall {
                0xffa7ac
            } else {
                0xfafafa
            });
            let mut item = row()
                .size(262., 56.)
                .radius(13.)
                .center_y()
                .px(17.)
                .gap(16.)
                .child(rune::icon(symbol, 23.).color(ink))
                .child(text(label).font(TextStyle::new(20., 600.)).color(ink));
            if selected {
                item = item.fill(Color::srgb(0xfafafa));
            }
            item
        };
        let mut menu = col()
            .key("pin-options")
            .anchored(&pin.pkg, Side::Top, Align::Center, 18.)
            .size(282., if pin.removable { 198. } else { 137. })
            .radius(23.)
            .border(1., Color::srgb(0x3d3947))
            .fill(Color::srgb(0x1c1924))
            .center()
            .gap(5.)
            .child(option(Action::AppInfo, "App info", &INFO))
            .child(option(Action::Unpin, "Unpin from home", &PIN));
        if pin.removable {
            menu = menu.child(option(Action::Uninstall, "Uninstall", &TRASH));
        }
        Some(menu)
    }
}

const INFO: Icon = Icon {
    name: "info",
    view: 24.,
    body: r#"<circle cx="12" cy="12" r="10" fill="none" stroke="currentColor" stroke-width="2"/><path d="M12 11V16M12 8V8.1" stroke="currentColor" stroke-width="2" stroke-linecap="round"/>"#,
};
const PIN: Icon = Icon {
    name: "pin",
    view: 24.,
    body: r#"<path d="M11.5 3 21 12.5M13 5 8.5 9.5H5L4 10.5 13.5 20 14.5 19V15.5L19 11M9 15 3 21" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
};
const TRASH: Icon = Icon {
    name: "trash",
    view: 24.,
    body: r#"<path d="M3 6H21M9 6V3H15V6M5 6L6 21H18L19 6M10 10V17M14 10V17" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
};
