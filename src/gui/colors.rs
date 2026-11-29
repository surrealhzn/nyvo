use gpui_kit::{Hsla, rgb};

pub struct Color(u32);

impl From<Color> for Hsla {
    fn from(color: Color) -> Self {
        rgb(color.0).into()
    }
}

const WHITE: Color = Color(0xffffff);
const BLACK: Color = Color(0x000000);
const NEUTRAL_950: Color = Color(0x0a0a0a);

pub enum Theme {
    Light,
    Dark,
    DarkAmoled,
}

impl Theme {
    pub const fn bg(&self) -> Color {
        use Theme::*;
        match self {
            Light => WHITE,
            Dark => NEUTRAL_950,
            DarkAmoled => BLACK,
        }
    }
}
