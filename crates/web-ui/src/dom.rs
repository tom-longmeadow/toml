
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use web_sys::{EventTarget};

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