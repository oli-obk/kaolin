use derive_setters::Setters;

/// Border for the flex container.
#[derive(Debug, Clone, Copy, PartialEq, Setters)]
pub struct Border<Color> {
    pub width: f32,
    #[setters(strip_option)]
    pub color: Option<Color>,
}

impl<Color> Default for Border<Color> {
    fn default() -> Self {
        Border {
            width: 0.0,
            color: None,
        }
    }
}

impl<Color> Border<Color> {
    /// alias for `Border::default()`
    pub fn new() -> Self {
        Border::default()
    }
}
