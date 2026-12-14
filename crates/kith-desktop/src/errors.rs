use gpui::SharedString;
use kith_core::Error;

pub fn sentence(error: &Error) -> SharedString {
    error.sentence().into()
}
