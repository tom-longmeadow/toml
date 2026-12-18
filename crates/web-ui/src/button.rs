use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::{Document, Element, HtmlButtonElement};
use crate::dom::bind_event;
 
 
pub fn add_button(
    doc: &Document,
    parent: &Element,
    class: &str,
    text: &str,
    on_click: impl FnMut() + 'static,
) -> Result<HtmlButtonElement, JsValue> {
    let btn: HtmlButtonElement = doc.create_element("button")?.dyn_into()?;
    btn.set_type("button");
    if !class.is_empty() {
        btn.set_class_name(class);
    }
    btn.set_text_content(Some(text));
    bind_event(&btn, "click", on_click)?;
    parent.append_child(&btn)?;
    Ok(btn)
}

/// Variant for toggle buttons (e.g., Play/Stop or Mute) that update their own label/class on click.
pub fn add_toggle_button(
    doc: &Document,
    parent: &Element,
    class: &str,
    text: &str,
    mut on_click: impl FnMut(&HtmlButtonElement) + 'static,
) -> Result<HtmlButtonElement, JsValue> {
    let btn: HtmlButtonElement = doc.create_element("button")?.dyn_into()?;
    btn.set_type("button");
    if !class.is_empty() {
        btn.set_class_name(class);
    }
    btn.set_text_content(Some(text));

    let btn_cb = btn.clone();
    bind_event(&btn, "click", move || on_click(&btn_cb))?;

    parent.append_child(&btn)?;
    Ok(btn)
}