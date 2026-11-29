#[macro_use]
mod base;
#[macro_use]
mod parts;
mod sound;
mod vkeyboard;
mod window;

pub use sound::Speaker;
pub use vkeyboard::VKeyboard;
pub use window::Window;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}
