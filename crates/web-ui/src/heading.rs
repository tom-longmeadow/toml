use wasm_bindgen::prelude::*;
use web_sys::{Document, Element};

 
pub fn add_heading(
    doc: &Document,
    parent: &Element,
    tag: &str,
    text: &str,
) -> Result<Element, JsValue> {
    let h = doc.create_element(tag)?;
    h.set_text_content(Some(text));
    parent.append_child(&h)?;
    Ok(h)
}