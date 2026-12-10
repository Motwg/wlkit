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
    base: XdgWmBase,
    surface: XdgSurface,
    top: XdgToplevel,
}

impl Xdg {
    pub(crate) fn new<X: XdgHost>(wl: &mut Wayland<X>, canvas: Canvas) -> Self {
        let base: XdgWmBase = wl.get(Ignore).unwrap();
        let surface = base.get_xdg_surface(canvas.surface(), wl.qh(), Ignore);
        let top = surface.get_toplevel(wl.qh(), Ignore);
        Xdg { base, surface, top }
    }
}
