pub(crate) mod state;

use crate::{
    base::{
        registry::{Ignore, Wayland},
        traits::KeyboardHost,
    },
    parts::{canvas::Canvas, keyboard::Keyboard},
};
use state::WindowState;
use wayland_protocols::xdg::shell::client::xdg_wm_base::XdgWmBase;

pub struct Window {
    wl: Wayland<WindowState>,
    _kb: Keyboard,
    canvas: Canvas,
    // xdg: Xdg,
}
impl Window {
    pub fn new(width: i32, height: i32) -> Self {
        let mut wl = Wayland::connect(WindowState::default()).unwrap();
        let _kb = Keyboard::new(&mut wl);
        let mut canvas = Canvas::new(&mut wl, width, height);

        let xdg_base: XdgWmBase = wl.get(Ignore).unwrap();
        let xdg_surface = xdg_base.get_xdg_surface(canvas.surface(), wl.qh(), ());
        let _xdg_top = xdg_surface.get_toplevel(wl.qh(), Ignore);
        canvas.init_buffer(&mut wl);
        Window { wl, _kb, canvas }
    }

    pub fn is_alive(&self) -> bool {
        !self.wl.state().closed()
    }

    pub fn keys(&self) -> &[u32] {
        self.wl.state().keys()
    }

    pub fn screen(&mut self) -> &mut Canvas {
        &mut self.canvas
    }

    pub fn pool(&mut self) -> usize {
        self.wl.roundtrip().unwrap()
    }
}

impl Default for Window {
    fn default() -> Self {
        Self::new(1920, 1080)
    }
}
