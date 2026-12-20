 use std::rc::Rc;

use wasm_bindgen::JsValue;
use web_sys::{Document, Element, HtmlCanvasElement};
use crate::{dom::add_canvas, Widget};

use tl_wgpu::{WgpuDevice, WgpuSurface};

pub struct GpuCanvas {
    canvas: HtmlCanvasElement,
    pub gpu: Rc<WgpuDevice>,
    pub surface: WgpuSurface,
}

impl GpuCanvas {
    pub fn mount(
        doc: &Document,
        parent: &Element,
        gpu: &Rc<WgpuDevice>,
        width: u32,
        height: u32,
    ) -> Result<Self, JsValue> {
        let canvas = add_canvas(doc, parent, width, height)?;
        let surface = gpu
            .create_surface(canvas.clone())
            .map_err(|e| JsValue::from_str(&e))?;

        Ok(Self {
            canvas,
            gpu: Rc::clone(gpu),
            surface,
        })
    }

    pub fn canvas(&self) -> &HtmlCanvasElement {
        &self.canvas
    }
}

impl Widget for GpuCanvas {
    fn root(&self) -> &Element {
        &self.canvas
    }
}