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
        canvas.surface().commit();

        while !wl.state().configured() {
            let _ = wl.blocking_dispatch();
        }
        Xdg {
            _base: base,
            _surface: surface,
            _top,
        }
    }
}

macro_rules! impl_xdg {
    ( $state:ty ) => {
        impl wayland_client::Dispatch<wayland_protocols::xdg::shell::client::xdg_wm_base::XdgWmBase, $crate::base::registry::Ignore>
            for $state
        {
            fn event(
                _state: &mut Self,
                proxy: &wayland_protocols::xdg::shell::client::xdg_wm_base::XdgWmBase,
                event: <wayland_protocols::xdg::shell::client::xdg_wm_base::XdgWmBase as wayland_client::Proxy>::Event,
                _data: &$crate::base::registry::Ignore,
                _conn: &wayland_client::Connection,
                _qhandle: &wayland_client::QueueHandle<Self>,
            ) {
                match event {
                    wayland_protocols::xdg::shell::client::xdg_wm_base::Event::Ping { serial } => {
                        proxy.pong(serial);
                    }
                    _ => {}
                }
            }
        }

        impl wayland_client::Dispatch<wayland_protocols::xdg::shell::client::xdg_surface::XdgSurface, $crate::base::registry::Ignore>
            for $state
        {
            fn event(
                state: &mut Self,
                proxy: &wayland_protocols::xdg::shell::client::xdg_surface::XdgSurface,
                event: <wayland_protocols::xdg::shell::client::xdg_surface::XdgSurface as wayland_client::Proxy>::Event,
                _data: &$crate::base::registry::Ignore,
                _conn: &wayland_client::Connection,
                _qhandle: &wayland_client::QueueHandle<Self>,
            ) {
                match event {
                    wayland_protocols::xdg::shell::client::xdg_surface::Event::Configure {
                        serial,
                    } => {
                        proxy.ack_configure(serial);
                        state.on_configure();
                    },
                    _ => {}
                }
            }
        }

        impl wayland_client::Dispatch<wayland_protocols::xdg::shell::client::xdg_toplevel::XdgToplevel, $crate::base::registry::Ignore>
            for $state
        {
            fn event(
                state: &mut Self,
                _proxy: &wayland_protocols::xdg::shell::client::xdg_toplevel::XdgToplevel,
                event: <wayland_protocols::xdg::shell::client::xdg_toplevel::XdgToplevel as wayland_client::Proxy>::Event,
                _data: &$crate::base::registry::Ignore,
                _conn: &wayland_client::Connection,
                _qhandle: &wayland_client::QueueHandle<Self>,
            ) {
                match event {
                    wayland_protocols::xdg::shell::client::xdg_toplevel::Event::Close {} => state.set_closed(),
                    _ => {}
                }
            }
        }
    };
}
