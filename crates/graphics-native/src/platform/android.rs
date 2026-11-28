//! Android: the event loop needs the AndroidApp handed to the
//! activity's entry point, which the Android app (Saga 1 step 9)
//! provides; the command line cannot open windows there.

use graphics_core::Error;
use winit::event_loop::EventLoop;

pub fn event_loop() -> Result<EventLoop<()>, Error> {
    Err(Error::Gpu(
        "windows on Android open from the Android app, not the command line".into(),
    ))
}
