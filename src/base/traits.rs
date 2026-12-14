use wayland_client::{
    Dispatch, WEnum,
    globals::GlobalListContents,
    protocol::{
        wl_buffer::WlBuffer, wl_compositor::WlCompositor, wl_keyboard::KeyState,
        wl_registry::WlRegistry, wl_shm::WlShm, wl_shm_pool::WlShmPool, wl_surface::WlSurface,
    },
};
use wayland_protocols::xdg::shell::client::{
    xdg_surface::XdgSurface, xdg_toplevel::XdgToplevel, xdg_wm_base::XdgWmBase,
};

use crate::base::registry::Ignore;

pub(crate) trait CanvasHost:
    Dispatch<WlRegistry, GlobalListContents>
    + Dispatch<WlCompositor, Ignore>
    + Dispatch<WlSurface, Ignore>
    + Dispatch<WlShm, Ignore>
    + Dispatch<WlShmPool, Ignore>
    + Dispatch<WlBuffer, Ignore>
    + 'static
{
}

pub(crate) trait KeyboardHost {
    fn keys(&self) -> &Vec<u32>;
    fn enter(&mut self, key: u32, key_state: WEnum<KeyState>);
    fn clear(&mut self);
}

pub(crate) trait XdgHost:
    Dispatch<WlRegistry, GlobalListContents>
    + Dispatch<XdgWmBase, Ignore>
    + Dispatch<XdgSurface, Ignore>
    + Dispatch<XdgToplevel, Ignore>
    + 'static
{
    fn on_configure(&mut self);
    fn configured(&self) -> bool;
    fn set_closed(&mut self);
    fn closed(&self) -> bool;
}
