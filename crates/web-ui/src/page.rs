use wasm_bindgen::prelude::*;
use web_sys::{Document, Element, Window};

pub struct Page {
    pub window: Window,
    pub document: Document,
    pub content: Element,
}

impl Page {
    pub fn mount() -> Result<Self, JsValue> {
        let window = web_sys::window().ok_or("No window")?;
        let document = window.document().ok_or("No document")?;
        let content = document.get_element_by_id("app").ok_or("Missing #app")?;

        Ok(Self {
            window,
            document,
            content,
        })
    }
}
