use crate::base::traits::CanvasHost;

#[derive(Default)]
pub(crate) struct OverlayState;
impl CanvasHost for OverlayState {}

impl_registry!(WindowState);
impl_canvas!(WindowState);
