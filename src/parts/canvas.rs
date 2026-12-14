use crate::base::{
    registry::{Ignore, Wayland},
    traits::CanvasHost,
};
use rustix::{
    fs::{MemfdFlags, memfd_create},
    io,
};
use std::{
    fs::File,
    io::Result,
    os::{fd::AsFd, unix::fs::FileExt},
};
use wayland_client::protocol::{
    wl_buffer::WlBuffer,
    wl_compositor::WlCompositor,
    wl_shm::{Format, WlShm},
    wl_shm_pool::WlShmPool,
    wl_surface::WlSurface,
};

struct Damager {
    x: i32,
    y: i32,
    dx: i32,
    dy: i32,
}

impl Damager {
    fn full(width: i32, height: i32) -> Self {
        Self {
            x: 0,
            y: 0,
            dx: width,
            dy: height,
        }
    }
}

pub struct Canvas {
    surface: WlSurface,
    width: i32,
    height: i32,
    file: File,
    buffer: WlBuffer,
}

impl Canvas {
    pub(crate) fn new<T: CanvasHost>(wl: &mut Wayland<T>, width: i32, height: i32) -> Self {
        let comp: WlCompositor = wl.get(Ignore).unwrap();
        let surface: WlSurface = comp.create_surface(wl.qh(), Ignore);
        surface.commit();
        let file = Self::reserve_space(wl, width, height)
            .expect("Could not create a buffer of given size");
        let buffer = Self::init_buffer(wl, width, height, &file);
        Canvas {
            surface,
            width,
            height,
            file,
            buffer,
        }
    }

    fn reserve_space<T: CanvasHost>(
        wl: &mut Wayland<T>,
        width: i32,
        height: i32,
    ) -> io::Result<File> {
        let _ = wl.roundtrip().unwrap();
        let file = File::from(memfd_create("screen", MemfdFlags::CLOEXEC)?);
        let _ = file.set_len((width * height * 4) as u64);
        Ok(file)
    }

    fn init_buffer<T: CanvasHost>(
        wl: &mut Wayland<T>,
        width: i32,
        height: i32,
        file: &File,
    ) -> WlBuffer {
        let shm: WlShm = wl.get(Ignore).unwrap();
        let pool: WlShmPool = shm.create_pool(file.as_fd(), width * height * 4, wl.qh(), Ignore);
        pool.create_buffer(
            0,
            width,
            height,
            width * 4,
            Format::Argb8888,
            wl.qh(),
            Ignore,
        )
    }

    fn damage_full(&self) -> Damager {
        Damager::full(self.width, self.height)
    }

    fn commit(&self, damager: Damager) {
        self.surface.attach(Some(&self.buffer), 0, 0);
        self.surface
            .damage_buffer(damager.x, damager.y, damager.dx, damager.dy);
        self.surface.commit();
    }

    pub(crate) fn init_commit(&self) {
        self.commit(Damager {
            x: 0,
            y: 0,
            dx: self.width,
            dy: self.height,
        });
    }

    pub fn write(&mut self, color: u32, x: i32, dx: i32, y: i32, dy: i32) -> Result<()> {
        let clamp = dx.min(self.width.saturating_sub(x));
        let bytes = color.to_le_bytes().repeat(clamp as usize);
        let rows = (dy).min(self.height.saturating_sub(y));
        for y_pos in y..y + rows {
            let _ = self
                .file
                .write_all_at(&bytes, ((y_pos * self.width + x) * 4) as u64);
        }
        self.commit(Damager {
            x,
            y,
            dx: clamp,
            dy: rows,
        });
        Ok(())
    }

    pub fn fill(&mut self, color: u32) -> Result<()> {
        let bytes = color
            .to_le_bytes()
            .repeat(self.width as usize * self.height as usize);
        let _ = self.file.write_all_at(&bytes, 0);
        self.commit(self.damage_full());
        Ok(())
    }

    pub fn update_with_buffer(&mut self, buffer: &[u32]) -> Result<()> {
        let bytes: Vec<u8> = buffer
            .iter()
            .flat_map(|dword| dword.to_le_bytes())
            .collect();
        self.file.write_all_at(&bytes, 0)?;
        self.commit(self.damage_full());
        Ok(())
    }

    pub fn destroy(&self) {
        self.surface.destroy()
    }

    pub(crate) fn surface(&self) -> &WlSurface {
        &self.surface
    }
}

macro_rules! impl_canvas {
    ( $state:ty ) => {
        wl_no_events!($state;
            wayland_client::protocol::wl_seat::WlSeat,
            wayland_client::protocol::wl_compositor::WlCompositor,
            wayland_client::protocol::wl_surface::WlSurface,
            wayland_client::protocol::wl_buffer::WlBuffer,
            wayland_client::protocol::wl_shm::WlShm,
            wayland_client::protocol::wl_shm_pool::WlShmPool
        );
    };
}
