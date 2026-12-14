#[macro_use]
mod base;
#[macro_use]
mod parts;
mod overlay;
mod sound;
mod vkeyboard;
mod window;

pub use overlay::Overlay;
pub use sound::Speaker;
pub use vkeyboard::VKeyboard;
pub use window::Window;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        todo!()
    }
}
