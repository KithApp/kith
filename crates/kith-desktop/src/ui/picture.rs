use gpui::{ImageSource, Img, ObjectFit, img, prelude::*};

pub fn picture(image: impl Into<ImageSource>, fit: ObjectFit) -> Img {
    img(image)
        .absolute()
        .inset_0()
        .size_full()
        .max_w_full()
        .max_h_full()
        .object_fit(fit)
}
