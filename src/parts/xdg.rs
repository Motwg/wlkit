use wayland_protocols::xdg::shell::client::{
    xdg_surface::XdgSurface, xdg_toplevel::XdgToplevel, xdg_wm_base::XdgWmBase,
};

use crate::{
    base::{
        registry::{Ignore, Wayland},
        traits::XdgHost,
    },
    parts::canvas::Canvas,
};

pub(crate) struct Xdg {
    _base: XdgWmBase,
    _surface: XdgSurface,
    _top: XdgToplevel,
}

impl Xdg {
    pub(crate) fn new<X: XdgHost>(wl: &mut Wayland<X>, canvas: &Canvas) -> Self {
        let base: XdgWmBase = wl.get(Ignore).unwrap();
        let surface = base.get_xdg_surface(canvas.surface(), wl.qh(), Ignore);
        let _top = surface.get_toplevel(wl.qh(), Ignore);
        Xdg {
            _base: base,
            _surface: surface,
            _top,
        }
    }
}
