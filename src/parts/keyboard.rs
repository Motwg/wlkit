use crate::{
    base::registry::{Ignore, Wayland},
    window::state::WindowState,
};
use wayland_client::protocol::{wl_keyboard::WlKeyboard, wl_seat::WlSeat};

pub struct Keyboard {
    _kb: WlKeyboard,
}
impl Keyboard {
    pub fn new(wl: &mut Wayland<WindowState>) -> Self {
        let seat: WlSeat = wl.get(Ignore).unwrap();
        let _kb: WlKeyboard = seat.get_keyboard(wl.qh(), Ignore);
        let _ = wl.roundtrip().unwrap();
        Keyboard { _kb }
    }
}

macro_rules! impl_keyboard {
    ( $state:ty ) => {
        impl wayland_client::Dispatch<wayland_client::protocol::wl_keyboard::WlKeyboard, $crate::base::registry::Ignore>
            for $state
        {
            fn event(
                state: &mut Self,
                _proxy: &wayland_client::protocol::wl_keyboard::WlKeyboard,
                event: <wayland_client::protocol::wl_keyboard::WlKeyboard as wayland_client::Proxy>::Event,
                _data: &$crate::base::registry::Ignore,
                _conn: &wayland_client::Connection,
                _qhandle: &wayland_client::QueueHandle<Self>,
            ) {
                match event {
                    wayland_client::protocol::wl_keyboard::Event::Leave {
                        serial: _,
                        surface: _,
                    } => {
                        state.clear();
                    }
                    wayland_client::protocol::wl_keyboard::Event::Key {
                        serial: _,
                        time: _,
                        key,
                        state: key_state,
                    } => state.enter(key, key_state),
                    _ => {}
                }
            }
        }
    };
}
