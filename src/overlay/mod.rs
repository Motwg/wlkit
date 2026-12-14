pub(crate) mod state;

pub struct Overlay {
    wl: Wayland<OverlayState>,
    canvas: Canvas,
}
