 use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::{Document, Element, HtmlInputElement};

 
pub fn add_slider(
    doc: &Document,
    parent: &Element,
    label: &str,
    min: f32,
    max: f32,
    init_val: f32,
    unit: &str,
    mut on_change: impl FnMut(f32) + 'static,
) -> Result<HtmlInputElement, JsValue> {
    let wrap = doc.create_element("label")?;
    wrap.set_class_name("slider");

    let title = doc.create_element("span")?;
    title.set_text_content(Some(label));

    let input: HtmlInputElement = doc.create_element("input")?.dyn_into()?;
    input.set_type("range");
    input.set_min(&min.to_string());
    input.set_max(&max.to_string());
    input.set_value(&init_val.to_string());

    let readout = doc.create_element("span")?;
    readout.set_class_name("slider-val");
    readout.set_text_content(Some(&format!("{init_val:.0} {unit}")));

    let input_cb = input.clone();
    let readout_cb = readout.clone();
    let unit_owned = unit.to_string();
    let cb = Closure::<dyn FnMut()>::new(move || {
        let v: f32 = input_cb.value().parse().unwrap_or(init_val);
        readout_cb.set_text_content(Some(&format!("{v:.0} {unit_owned}")));
        on_change(v);
    });
    input.set_oninput(Some(cb.as_ref().unchecked_ref()));
    cb.forget();

    wrap.append_child(&title)?;
    wrap.append_child(&input)?;
    wrap.append_child(&readout)?;
    parent.append_child(&wrap)?;
    Ok(input)
}
