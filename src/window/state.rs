use wayland_client::{
    Connection, Dispatch, Proxy, QueueHandle, WEnum, protocol::wl_keyboard::KeyState,
};
use wayland_protocols::xdg::shell::client::{
    xdg_surface::{self, XdgSurface},
    xdg_toplevel::{self, XdgToplevel},
    xdg_wm_base::{self, XdgWmBase},
};

use crate::base::{
    registry::Ignore,
    traits::{CanvasHost, KeyboardHost, XdgHost},
};

#[derive(Default)]
pub(crate) struct WindowState {
    keys: Vec<u32>,
    closed: bool,
}
impl WindowState {
    pub(crate) fn closed(&self) -> bool {
        self.closed
    }
}
impl CanvasHost for WindowState {}
impl XdgHost for WindowState {}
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
// wl_no_events!(WindowState; XdgWmBase, XdgToplevel, XdgSurface);

impl Dispatch<XdgSurface, Ignore> for WindowState {
    fn event(
        _state: &mut Self,
        proxy: &XdgSurface,
        event: <XdgSurface as Proxy>::Event,
        _data: &Ignore,
        _conn: &Connection,
        _qhandle: &QueueHandle<Self>,
    ) {
        match event {
            xdg_surface::Event::Configure { serial } => proxy.ack_configure(serial),
            _ => {}
        }
    }
}

impl Dispatch<XdgWmBase, Ignore> for WindowState {
    fn event(
        _state: &mut Self,
        proxy: &XdgWmBase,
        event: <XdgWmBase as Proxy>::Event,
        _data: &Ignore,
        _conn: &Connection,
        _qhandle: &QueueHandle<Self>,
    ) {
        match event {
            xdg_wm_base::Event::Ping { serial } => {
                proxy.pong(serial);
            }
            _ => {}
        }
    }
}

impl Dispatch<XdgToplevel, Ignore> for WindowState {
    fn event(
        state: &mut Self,
        _proxy: &XdgToplevel,
        event: <XdgToplevel as Proxy>::Event,
        _data: &Ignore,
        _conn: &Connection,
        _qhandle: &QueueHandle<Self>,
    ) {
        match event {
            xdg_toplevel::Event::Close {} => state.closed = true,
            _ => {}
        }
    }
}
