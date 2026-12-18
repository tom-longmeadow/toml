use std::rc::Rc;
 
use wasm_bindgen::{JsCast, JsValue}; 
use web_sys::{Document, Element, HtmlCanvasElement}; 
use tl_wgpu::{WgpuDevice, WgpuSurface};  

pub fn add_canvas(
    doc: &Document,
    parent: &Element,
    width: u32,
    height: u32,
) -> Result<HtmlCanvasElement, JsValue> {
    let canvas: HtmlCanvasElement = doc.create_element("canvas")?.dyn_into()?;
    canvas.set_width(width);
    canvas.set_height(height);
    parent.append_child(&canvas)?;
    Ok(canvas)
}

 
pub struct GpuCanvas {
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
            .create_surface(canvas)
            .map_err(|e| JsValue::from_str(&e))?;

        Ok(Self {
            gpu: Rc::clone(gpu),
            surface,
        })
    }
}

