use wayland_client::{WEnum, protocol::wl_keyboard::KeyState};

use crate::base::traits::{CanvasHost, KeyboardHost, XdgHost};

#[derive(Default)]
pub(crate) struct WindowState {
    keys: Vec<u32>,
    configured: bool,
    closed: bool,
}
impl CanvasHost for WindowState {}
impl XdgHost for WindowState {
    fn on_configure(&mut self) {
        self.configured = true
    }

    fn configured(&self) -> bool {
        self.configured
    }

    fn set_closed(&mut self) {
        self.closed = true;
    }

    fn closed(&self) -> bool {
        self.closed
    }
}
impl KeyboardHost for WindowState {
    fn keys(&self) -> &Vec<u32> {
        &self.keys
    }

    fn enter(&mut self, key: u32, key_state: WEnum<KeyState>) {
        match key_state {
            WEnum::Value(KeyState::Pressed) => {
                self.keys.push(key);
            }
            WEnum::Value(KeyState::Released) => {
                self.keys.retain(|&x| x != key);
            }
            _ => {}
        }
    }

    fn clear(&mut self) {
        self.keys.clear();
    }
}

impl_registry!(WindowState);
impl_keyboard!(WindowState);
impl_canvas!(WindowState);
impl_xdg!(WindowState);
