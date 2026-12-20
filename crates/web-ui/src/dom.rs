use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{Document, Element, Event, EventTarget, HtmlButtonElement, HtmlCanvasElement};

/// Shared internal helper for creating and appending basic elements.
fn add_el(
    doc: &Document,
    parent: &Element,
    tag: &str,
    class: &str,
    text: Option<&str>,
) -> Result<Element, JsValue> {
    let el = doc.create_element(tag)?;
    if !class.is_empty() {
        el.set_class_name(class);
    }
    if let Some(t) = text {
        el.set_text_content(Some(t));
    }
    parent.append_child(&el)?;
    Ok(el)
}

pub fn add_div(doc: &Document, parent: &Element, class: &str) -> Result<Element, JsValue> {
    add_el(doc, parent, "div", class, None)
}

pub fn add_span(
    doc: &Document,
    parent: &Element,
    class: &str,
    text: &str,
) -> Result<Element, JsValue> {
    add_el(doc, parent, "span", class, Some(text))
}

pub fn add_heading(
    doc: &Document,
    parent: &Element,
    tag: &str,
    text: &str,
) -> Result<Element, JsValue> {
    add_el(doc, parent, tag, "", Some(text))
}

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

pub fn add_button(
    doc: &Document,
    parent: &Element,
    class: &str,
    text: &str,
    mut on_click: impl FnMut() + 'static,
) -> Result<HtmlButtonElement, JsValue> {
    add_toggle_button(doc, parent, class, text, move |_| on_click())
}

/// Variant for buttons (e.g., Play/Stop or Mute) that update their own label or class on click.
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

/// Attaches a zero-argument event listener (leaks closure for static lifetime).
pub fn bind_event(
    target: &EventTarget,
    event_name: &str,
    mut handler: impl FnMut() + 'static,
) -> Result<(), JsValue> {
    let cb = Closure::<dyn FnMut()>::new(move || handler());
    target.add_event_listener_with_callback(event_name, cb.as_ref().unchecked_ref())?;
    cb.forget();
    Ok(())
}

/// Attaches a typed event listener when the `Event` object is needed (e.g., `input`, `keydown`).
pub fn bind_event_with<E: JsCast + 'static>(
    target: &EventTarget,
    event_name: &str,
    mut handler: impl FnMut(E) + 'static,
) -> Result<(), JsValue> {
    let cb = Closure::<dyn FnMut(Event)>::new(move |e: Event| {
        if let Ok(typed) = e.dyn_into::<E>() {
            handler(typed);
        }
    });
    target.add_event_listener_with_callback(event_name, cb.as_ref().unchecked_ref())?;
    cb.forget();
    Ok(())
}
