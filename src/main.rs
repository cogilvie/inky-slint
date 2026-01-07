mod driver;

use slint::{Rgb8Pixel, Timer, TimerMode};
use std::rc::Rc;

slint::include_modules!();

struct InkyPlatform {
    window: Rc<slint::platform::software_renderer::MinimalSoftwareWindow>,
}

impl slint::platform::Platform for InkyPlatform {
    fn create_window_adapter(
        &self,
    ) -> Result<Rc<dyn slint::platform::WindowAdapter>, slint::PlatformError> {
        Ok(self.window.clone())
    }
    fn duration_since_start(&self) -> core::time::Duration {
        static INITIAL_INSTANT: std::sync::OnceLock<std::time::Instant> =
            std::sync::OnceLock::new();
        let the_beginning = *INITIAL_INSTANT.get_or_init(std::time::Instant::now);
        std::time::Instant::now() - the_beginning
    }
}

fn main() -> ! {
    let eeprom = inky::eeprom::EEPROM::try_new().expect("Failed to initialize eeprom");

    let inky = inky::inky::Inky::try_from(eeprom).expect("Failed to create Inky");

    let mut inky_renderer = driver::InkyRenderer::new(inky);

    let display_width: usize = inky_renderer.display_width();
    let display_height: usize = inky_renderer.display_height();

    // -------- Setup the Slint backend --------
    let window = slint::platform::software_renderer::MinimalSoftwareWindow::new(Default::default());
    window.set_size(slint::PhysicalSize::new(display_width as u32, display_height as u32));
    slint::platform::set_platform(Box::new(InkyPlatform { window: window.clone() })).unwrap();

    // -------- Configure the UI --------
    let ui = AppWindow::new().expect("Failed to load UI");

    // let mut buffer1 = [Rgb565Pixel(0); DISPLAY_WIDTH * DISPLAY_HEIGHT];
    let pixel_count = display_width * display_height;
    let mut buffer = vec![Rgb8Pixel { r: 0, g: 0, b: 0 }; pixel_count];

    let timer = Timer::default();
    let ui_handle = ui.as_weak();
    timer.start(TimerMode::Repeated, std::time::Duration::from_secs(60), move || {
        let ui = ui_handle.unwrap();
        ui.set_counter(ui.get_counter() + 1);
    });

    loop {
        slint::platform::update_timers_and_animations();
        window.draw_if_needed(|renderer| {
            print!("Starting a new frame render\n");

            // Do the rendering!
            renderer.render(&mut buffer, display_width);

            inky_renderer.render(&buffer);
        });
    }
}
