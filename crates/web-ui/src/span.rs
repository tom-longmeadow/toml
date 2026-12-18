use wasm_bindgen::{JsValue};
use web_sys::{Document, Element};

pub fn add_span(
    doc: &Document,
    parent: &Element,
    class: &str,
    text: &str,
) -> Result<Element, JsValue> {
    let span = doc.create_element("span")?;
    if !class.is_empty() {
        span.set_class_name(class);
    }
    span.set_text_content(Some(text));
    parent.append_child(&span)?;
    Ok(span)
}