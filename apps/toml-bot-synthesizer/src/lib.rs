use tl_web_ui::{Page, Synth};
use wasm_bindgen::prelude::*;

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    let page = Page::mount()?;
    Synth::mount(&page)?;
    Ok(())
}