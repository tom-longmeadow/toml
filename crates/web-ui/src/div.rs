use wasm_bindgen::prelude::*;
use web_sys::{Document, Element};
 
pub fn add_div(doc: &Document, parent: &Element, class_name: &str) -> Result<Element, JsValue> {
    let div = doc.create_element("div")?;
    div.set_class_name(class_name);
    parent.append_child(&div)?;
    Ok(div)
}