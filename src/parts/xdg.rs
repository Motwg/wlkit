use wayland_protocols::xdg::shell::client::{
    xdg_surface::XdgSurface, xdg_toplevel::XdgToplevel, xdg_wm_base::XdgWmBase,
};

use crate::{
    base::{
        registry::{Ignore, Wayland},
        traits::XdgHost,
    },
    parts::canvas::Canvas,
    window::state::WindowState,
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

// impl wayland_client::Dispatch<wayland_protocols::xdg::shell::client::xdg_surface::XdgSurface, Ignore>
//     for XdgHost
// {
//     fn event(
//         state: &mut Self,
//         proxy: &wayland_protocols::xdg::shell::client::xdg_surface::XdgSurface,
//         event: <wayland_protocols::xdg::shell::client::xdg_surface::XdgSurface as wayland_client::Proxy>::Event,
//         _data: &Ignore,
//         _conn: &wayland_client::Connection,
//         _qhandle: &wayland_client::QueueHandle<Self>,
//     ) {
//         match event {
//             wayland_protocols::xdg::shell::client::xdg_surface::Event::Configure {
//                 serial,
//             } => {proxy.ack_configure(serial); state.},
//             _ => {}
//         }
//     }
// }

macro_rules! impl_xdg {
    ( $state:ty ) => {
        impl wayland_client::Dispatch<wayland_protocols::xdg::shell::client::xdg_wm_base::XdgWmBase, Ignore>
            for $state
        {
            fn event(
                _state: &mut Self,
                proxy: &wayland_protocols::xdg::shell::client::xdg_wm_base::XdgWmBase,
                event: <wayland_protocols::xdg::shell::client::xdg_wm_base::XdgWmBase as wayland_client::Proxy>::Event,
                _data: &Ignore,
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

        impl wayland_client::Dispatch<wayland_protocols::xdg::shell::client::xdg_surface::XdgSurface, Ignore>
            for $state
        {
            fn event(
                state: &mut Self,
                proxy: &wayland_protocols::xdg::shell::client::xdg_surface::XdgSurface,
                event: <wayland_protocols::xdg::shell::client::xdg_surface::XdgSurface as wayland_client::Proxy>::Event,
                _data: &Ignore,
                _conn: &wayland_client::Connection,
                _qhandle: &wayland_client::QueueHandle<Self>,
            ) {
                match event {
                    wayland_protocols::xdg::shell::client::xdg_surface::Event::Configure {
                        serial,
                    } => {proxy.ack_configure(serial); state.},
                    _ => {}
                }
            }
        }

        impl wayland_client::Dispatch<wayland_protocols::xdg::shell::client::xdg_toplevel::XdgToplevel, Ignore>
            for $state
        {
            fn event(
                state: &mut Self,
                _proxy: &wayland_protocols::xdg::shell::client::xdg_toplevel::XdgToplevel,
                event: <wayland_protocols::xdg::shell::client::xdg_toplevel::XdgToplevel as wayland_client::Proxy>::Event,
                _data: &Ignore,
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
