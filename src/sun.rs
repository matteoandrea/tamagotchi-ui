use embedded_graphics::{
    mono_font::{MonoTextStyle, ascii::FONT_6X10},
    pixelcolor::Rgb565,
    prelude::*,
    primitives::{Circle, PrimitiveStyle},
    text::Text,
};

use crate::Ui;

impl Ui {
    /// Desenha um sol amarelo com uma legenda, em QUALQUER destino RGB565.
    pub fn sun<D>(screen: &mut D) -> Result<(), D::Error>
    where
        D: DrawTarget<Color = Rgb565>,
    {
        screen.clear(Rgb565::WHITE)?;

        Circle::new(Point::new(80, 40), 80)
            .into_styled(PrimitiveStyle::with_fill(Rgb565::YELLOW))
            .draw(screen)?;

        Text::new(
            "sol",
            Point::new(110, 150),
            MonoTextStyle::new(&FONT_6X10, Rgb565::WHITE),
        )
        .draw(screen)?;

        Ok(())
    }
}
