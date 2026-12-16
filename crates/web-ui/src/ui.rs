use tl_rtos::WorkerTelemetry;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::{Document, Element, HtmlButtonElement, HtmlCanvasElement, HtmlInputElement};

/// Creates a `<div>` with `class_name` and appends it to `parent`.
pub fn mount_div(doc: &Document, parent: &Element, class_name: &str) -> Result<Element, JsValue> {
    let div = doc.create_element("div")?;
    div.set_class_name(class_name);
    parent.append_child(&div)?;
    Ok(div)
}

/// Creates a heading (`h1`, `h2`, etc.) with `text` and appends it to `parent`.
pub fn mount_heading(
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

/// Creates a `<button>` with `label` and wires its `onclick` callback.
pub fn mount_button(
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

/// Creates a labeled `<input type="range">` with a live value readout `<span>`.
pub fn mount_slider(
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

/// Creates a `<canvas>` with explicit pixel dimensions and appends it to `parent`.
pub fn mount_canvas(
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

/// Reusable HUD element for displaying `tl_rtos::WorkerTelemetry`.
pub struct TelemetryHud {
    el: Element,
}

impl TelemetryHud {
    pub fn mount(doc: &Document, parent: &Element) -> Result<Self, JsValue> {
        let el = doc.create_element("div")?;
        el.set_class_name("telemetry-hud");
        el.set_text_content(Some("CPU: --% | Rate: -- Hz | Skips: 0"));
        parent.append_child(&el)?;
        Ok(Self { el })
    }

    pub fn update(&self, telem: &WorkerTelemetry) {
        self.el.set_text_content(Some(&format!(
            "CPU: {:.1}% | Rate: {:.0} Hz | Skips: {}",
            telem.utilization, telem.hz, telem.skip_count
        )));
    }
}