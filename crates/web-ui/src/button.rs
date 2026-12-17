use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::{Document, Element, HtmlButtonElement};

 
 
pub fn add_button(
    doc: &Document,
    parent: &Element,
    label: &str,
    mut on_click: impl FnMut(HtmlButtonElement) + 'static,
) -> Result<HtmlButtonElement, JsValue> {
    let btn: HtmlButtonElement = doc.create_element("button")?.dyn_into()?;
    btn.set_text_content(Some(label));

    let btn_cb = btn.clone();
    let cb = Closure::<dyn FnMut()>::new(move || on_click(btn_cb.clone()));
    btn.set_onclick(Some(cb.as_ref().unchecked_ref()));
    cb.forget();

    parent.append_child(&btn)?;
    Ok(btn)
}