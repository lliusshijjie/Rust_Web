use wasm_bindgen::prelude::*;

mod full_app;

use full_app::FullApp;

// This is the entry point for the web app
#[wasm_bindgen(start)]
pub fn main() {
    yew::Renderer::<FullApp>::new().render();
}