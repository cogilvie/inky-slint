use dither_lib::ditherer::Dither;

static PALETTE: &[dither_lib::color::RGB<u8>] = &[
    dither_lib::color::RGB(0x00, 0x00, 0x00), //Black
    dither_lib::color::RGB(0xFF, 0xFF, 0xFF), //White
    dither_lib::color::RGB(0xFF, 0xFF, 0x00), //Yellow
    dither_lib::color::RGB(0xFF, 0x00, 0x00), //Red
    dither_lib::color::RGB(0x00, 0x00, 0xFF), //Blue
    dither_lib::color::RGB(0x00, 0xFF, 0x00), //Green
];

fn map_colour(pixel: dither_lib::color::RGB<u8>) -> inky::core::colors::Color {
    match (pixel.0, pixel.1, pixel.2) {
        (0x00, 0x00, 0x00) => inky::core::colors::Color::Black,
        (0xFF, 0xFF, 0xFF) => inky::core::colors::Color::White,
        (0xFF, 0xFF, 0x00) => inky::core::colors::Color::Yellow,
        (0xFF, 0x00, 0x00) => inky::core::colors::Color::Red,
        (0x00, 0x00, 0xFF) => inky::core::colors::Color::Blue,
        (0x00, 0xFF, 0x00) => inky::core::colors::Color::Green,
        _ => inky::core::colors::Color::White, // Fallback to white
    }
}

pub struct InkyRenderer {
    inky: inky::inky::Inky,
    ditherer: dither_lib::ditherer::Ditherer,
    quantization_fn: Box<
        dyn Fn(
            dither_lib::color::RGB<f64>,
        ) -> (dither_lib::color::RGB<f64>, dither_lib::color::RGB<f64>),
    >,
}

impl InkyRenderer {
    pub fn new(inky: inky::inky::Inky) -> Self {
        let ditherer = dither_lib::ditherer::floyd_steinberg_ditherer();
        let quantization_fn = dither_lib::color::palette::quantize(PALETTE);
        InkyRenderer { inky, ditherer, quantization_fn: Box::new(quantization_fn) }
    }
    pub fn render(&mut self, buffer: &[slint::Rgb8Pixel]) {
        let canvas = self.inky.canvas_mut();

        if let Some(input_image) = dither_lib::img::Img::new(
            buffer
                .iter()
                .map(|pixel| {
                    dither_lib::color::RGB::<f64>(pixel.r.into(), pixel.g.into(), pixel.b.into())
                })
                .collect::<Vec<_>>(),
            canvas.width() as u32,
        ) {
            let output_img = self
                .ditherer
                .dither(input_image, &self.quantization_fn)
                .convert_with(|rgb| rgb.convert_with(dither_lib::clamp_f64_to_u8));

            let mut row = 0;
            for pixels in output_img.into_vec().chunks(canvas.width()) {
                for (col, pixel) in pixels.iter().enumerate() {
                    let color = map_colour(*pixel);
                    canvas.set_pixel(col, row, &color);
                }
                row += 1;
            }

            self.inky.update().expect("Failed to update display");
        }
    }

    pub fn display_width(&self) -> usize {
        self.inky.canvas().width()
    }

    pub fn display_height(&self) -> usize {
        self.inky.canvas().height()
    }
}
