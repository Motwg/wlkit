pub(crate) mod state;

use crate::{
    base::{
        registry::Wayland,
        traits::{KeyboardHost, XdgHost},
    },
    parts::{canvas::Canvas, keyboard::Keyboard, xdg::Xdg},
};
use state::WindowState;

pub struct Window {
    wl: Wayland<WindowState>,
    _kb: Keyboard,
    canvas: Canvas,
    _xdg: Xdg,
}
impl Window {
    pub fn new(width: i32, height: i32) -> Self {
        let mut wl = Wayland::connect(WindowState::default()).unwrap();
        let _kb = Keyboard::new(&mut wl);
        let canvas = Canvas::new(&mut wl, width, height);
        let mut _xdg = Xdg::new(&mut wl, &canvas);
        canvas.init_commit();
        Window {
            wl,
            _kb,
            canvas,
            _xdg,
        }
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
