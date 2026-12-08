use embedded_graphics::geometry::Size;

mod sun;

pub struct Ui;

impl Ui {
    /// Largura/altura do T-Watch S3 em `u16` (é o tipo que o `mipidsi` pede).
    pub const SCREEN_WIDTH: u16 = 240;
    pub const SCREEN_HEIGHT: u16 = 240;

    /// O mesmo tamanho como `Size` (`u32`), que é o tipo do `embedded-graphics` e do simulador.
    pub const SCREEN_SIZE_SIMULATION: Size =
        Size::new(Self::SCREEN_WIDTH as u32, Self::SCREEN_HEIGHT as u32);
}
