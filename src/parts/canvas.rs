use crate::base::{
    registry::{Ignore, Wayland},
    traits::CanvasHost,
};
use rustix::fs::{MemfdFlags, memfd_create};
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
    buffer: Option<WlBuffer>,
    file: Option<File>,
}

impl Canvas {
    pub(crate) fn new<T: CanvasHost>(wl: &mut Wayland<T>, width: i32, height: i32) -> Self {
        let comp: WlCompositor = wl.get(Ignore).unwrap();
        let surface: WlSurface = comp.create_surface(wl.qh(), Ignore);
        Canvas {
            surface,
            width,
            height,
            buffer: None,
            file: None,
        }
    }

    pub(crate) fn init_buffer<T: CanvasHost>(&mut self, wl: &mut Wayland<T>) {
        self.surface.commit();
        let _ = wl.roundtrip().unwrap();

        let shm: WlShm = wl.get(Ignore).unwrap();
        let file = memfd_create("screen", MemfdFlags::CLOEXEC)
            .map(File::from)
            .unwrap();
        file.set_len((self.width * self.height * 4) as u64)
            .expect("Could not create buffer of enough size");
        let pool: WlShmPool =
            shm.create_pool(file.as_fd(), self.width * self.height * 4, wl.qh(), Ignore);
        let buffer: WlBuffer = pool.create_buffer(
            0,
            self.width,
            self.height,
            self.width * 4,
            Format::Argb8888,
            wl.qh(),
            Ignore,
        );
        let _ = self.surface.attach(Some(&buffer), 0, 0);
        self.buffer = Some(buffer);
        self.file = Some(file);
        self.surface.commit();
        let _ = wl.roundtrip().unwrap();
    }

    fn damage_full(&self) -> Damager {
        Damager::full(self.width, self.height)
    }

    fn commit(&self, damager: Damager) {
        self.surface.attach(self.buffer.as_ref(), 0, 0);
        self.surface
            .damage_buffer(damager.x, damager.y, damager.dx, damager.dy);
        self.surface.commit();
    }

    pub fn write(&mut self, color: u32, x: i32, dx: i32, y: i32, dy: i32) -> Result<()> {
        let clamp = dx.min(self.width.saturating_sub(x));
        let bytes = color.to_le_bytes().repeat(clamp as usize);
        let rows = (dy).min(self.height.saturating_sub(y));
        for y_pos in y..y + rows {
            self.file
                .as_ref()
                .expect("Canvas has no file")
                .write_all_at(&bytes, ((y_pos * self.width + x) * 4) as u64)?;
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
        self.file
            .as_ref()
            .expect("Canvas has no file")
            .write_all_at(&bytes, 0)?;
        self.commit(self.damage_full());
        Ok(())
    }

    pub fn update_with_buffer(&mut self, buffer: &[u32]) -> Result<()> {
        let bytes: Vec<u8> = buffer
            .iter()
            .flat_map(|dword| dword.to_le_bytes())
            .collect();
        self.file
            .as_ref()
            .expect("Canvas has no file")
            .write_all_at(&bytes, 0)?;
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
