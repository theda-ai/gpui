#![no_main]

mod counter;

use std::borrow::Cow;

use counter::Counter;
use gpui::{AppContext, WindowOptions};
use wasm_bindgen::prelude::*;

#[wasm_bindgen(start)]
pub fn start() {
    gpui_platform::web_init();
    gpui_platform::single_threaded_web().run(|cx| {
        // GPUI's canvas cannot use CSS or system fonts directly.
        cx.text_system()
            .add_fonts(vec![Cow::Borrowed(include_bytes!(
                "../fonts/IBMPlexSans-Regular.ttf"
            ))])
            .expect("load the demo's IBM Plex Sans font");

        let window = cx.open_window(WindowOptions::default(), |window, cx| {
            cx.new(|cx| {
                cx.observe_window_appearance(window, |_, _, cx| cx.notify())
                    .detach();
                Counter::default()
            })
        });

        cx.spawn(async move |_| {
            let result = window.await;
            if let Some(status) = web_sys::window()
                .and_then(|window| window.document())
                .and_then(|document| document.get_element_by_id("status"))
            {
                match result {
                    Ok(_) => status.remove(),
                    Err(error) => status.set_text_content(Some(&format!(
                        "Could not open the GPUI demo window: {error}"
                    ))),
                }
            }
        })
        .detach();
    });
}
