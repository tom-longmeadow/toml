use tl_web_ui::{Page, Synth};
use wasm_bindgen::prelude::*;

use std::rc::Rc;
use tl_wgpu::WgpuDevice;
use wasm_bindgen_futures::spawn_local;

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    let page = Page::mount()?;
    spawn_local(async move {
        let gpu = Rc::new(
            WgpuDevice::new()
                .await
                .expect("Failed to initialize WebGPU device"),
        );
        let _ = Synth::mount(&page, &gpu);
    });
    Ok(())
}