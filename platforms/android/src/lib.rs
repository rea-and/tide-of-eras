//! Android entry point. Built as `libtide_of_eras_android.so`; miniquad's Java `MainActivity`
//! loads it and calls `quad_main`, which runs the same game loop as the desktop binary.
use macroquad::prelude::*;

fn window_conf() -> Conf {
    tide_of_eras::app::window_conf()
}

#[macroquad::main(window_conf)]
async fn main() {
    tide_of_eras::run().await;
}

unsafe extern "C" {
    fn _exit(code: i32) -> !;
}

/// Called by miniquad's native activity glue once the GL surface exists.
#[unsafe(no_mangle)]
pub extern "C" fn quad_main() {
    // When Android destroys the activity, macroquad drops its audio context and quad-snd's
    // OpenSL thread panics on its closed channel (then a destructor panics on the wrong thread),
    // which aborts the process and can show an "app has stopped" dialog. The process is
    // shutting down anyway, so leave quietly instead.
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let msg = info.to_string();
        if msg.contains("RecvError") || msg.contains("THREAD_ID") || msg.contains("panic in a destructor") {
            unsafe { _exit(0) }
        }
        default(info);
    }));
    main();
}
