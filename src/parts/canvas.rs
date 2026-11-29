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
use wayland_client::{
    Proxy,
    protocol::{
        wl_buffer::WlBuffer,
        wl_compositor::WlCompositor,
        wl_shm::{Format, WlShm},
        wl_shm_pool::WlShmPool,
        wl_surface::WlSurface,
    },
};

struct Damager {
    x: u32,
    y: u32,
    dx: u32,
    dy: u32,
}

impl Damager {
    fn full(width: u32, height: u32) -> Self {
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
    _buffer: WlBuffer,
    _file: File,
    _width: u32,
    _height: u32,
}

impl Canvas {
    pub(crate) fn new<T: CanvasHost>(wl: &mut Wayland<T>, width: i32, height: i32) -> Self {
        let comp: WlCompositor = wl.get(Ignore).unwrap();
        let surface: WlSurface = comp.create_surface(wl.qh(), Ignore);

        let shm: WlShm = wl.get(Ignore).unwrap();
        let file = memfd_create("screen", MemfdFlags::CLOEXEC)
            .map(File::from)
            .unwrap();
        file.set_len((width * height * 4) as u64)
            .expect("Could not create buffer of enough size");
        let pool: WlShmPool = shm.create_pool(file.as_fd(), width * height * 4, wl.qh(), Ignore);
        let buffer: WlBuffer = pool.create_buffer(
            0,
            width,
            height,
            width * 4,
            Format::Argb8888,
            wl.qh(),
            Ignore,
        );
        let _ = surface.attach(Some(&buffer), 0, 0);
        surface.commit();
        let _ = wl.roundtrip().unwrap();
        Canvas {
            surface,
            _buffer: buffer,
            _file: file,
            _width: width as u32,
            _height: height as u32,
        }
    }

    fn damage_full(&self) -> Damager {
        Damager::full(self._width, self._height)
    }

    fn commit(&self, damager: Damager) {
        self.surface.attach(Some(&self._buffer), 0, 0);
        self.surface.damage_buffer(
            damager.x as i32,
            damager.y as i32,
            damager.dx as i32,
            damager.dy as i32,
        );
        self.surface.commit();
    }

    pub fn write(&mut self, color: u32, x: u32, dx: u32, y: u32, dy: u32) -> Result<()> {
        let clamp = dx.min(self._width.saturating_sub(x));
        let bytes = color.to_le_bytes().repeat(clamp as usize);
        let rows = (dy).min(self._height.saturating_sub(y));
        for y_pos in y..y + rows {
            self._file
                .write_all_at(&bytes, ((y_pos * self._width + x) * 4) as u64)?;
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
            .repeat(self._width as usize * self._height as usize);
        self._file.write_all_at(&bytes, 0)?;
        self.commit(self.damage_full());
        Ok(())
    }

    pub fn update_with_buffer(&mut self, buffer: &[u32]) -> Result<()> {
        let bytes: Vec<u8> = buffer
            .iter()
            .flat_map(|dword| dword.to_le_bytes())
            .collect();
        self._file.write_all_at(&bytes, 0)?;
        self.commit(self.damage_full());
        Ok(())
    }

    pub fn is_alive(&self) -> bool {
        self.surface.is_alive()
    }

    pub(crate) fn surface(&self) -> &WlSurface {
        &self.surface
    }
}
