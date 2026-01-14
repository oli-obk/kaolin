//! ## Renderers
//! the things that get the commands and draw stuff on the screen.

use crate::kaolin::scope::KaolinScope;

/// ### Renderer Trait
/// A renderer is responsible for taking a layout tree defined using Kaolin,
/// and converting it into actual drawing commands for a specific graphics backend.
/// This trait defines the interface that all renderers must implement.
pub trait KaolinRenderer<Color>
where
    Color: crate::style::KaolinColor,
{
    type CustomData<'a>
    where
        Self: 'a;
    /// Draw the layout defined in the provided closure onto the target.
    /// The closure receives a `KaolinScope` which can be used to define the layout
    /// and add elements to it.
    /// The renderer should take the returned scope and conclude it, generating
    /// the commands via [`kaolin::commands::RenderCommands::new`].
    fn draw<'frame>(
        &mut self,
        draw_fn: impl FnOnce(
            KaolinScope<'frame, Color, Self::CustomData<'frame>>,
        ) -> KaolinScope<'frame, Color, Self::CustomData<'frame>>,
    ) where
        Self: 'frame;
}

#[cfg(feature = "raylib")]
pub mod raylib;

#[cfg(not(feature = "raylib"))]
#[cfg(feature = "embedded")]
pub mod embedded;
