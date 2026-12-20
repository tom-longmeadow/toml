use std::cell::RefCell;
use std::rc::Rc;

use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{Document, Element, Window}; 
use crate::Widget;

mod synth;   
pub use synth::*;  


/// Top-level browser entry point that resolves `#app` and hosts the root widget tree.
pub struct Page {
    pub window: Window,
    pub document: Document,
    pub content: Element,
}

impl Page {
    /// Mounts onto the default `#app` element from your HTML shell.
    pub fn mount() -> Result<Self, JsValue> {
        Self::mount_id("app")
    }

    /// Mounts onto any element by DOM `id`.
    pub fn mount_id(id: &str) -> Result<Self, JsValue> {
        let window = web_sys::window().ok_or("No window")?;
        let document = window.document().ok_or("No document")?;
        let content = document
            .get_element_by_id(id)
            .ok_or_else(|| format!("Missing #{id}"))?;

        Ok(Self {
            window,
            document,
            content,
        })
    }

    /// Starts a `requestAnimationFrame` render/update loop passing `dt` in seconds.
    pub fn run_loop(&self, mut tick: impl FnMut(f64) + 'static) {
        let f: Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>> = Rc::new(RefCell::new(None));
        let g = Rc::clone(&f);
        let win = self.window.clone();
        let mut last_ms: Option<f64> = None;

        *g.borrow_mut() = Some(Closure::new(move |now_ms: f64| {
            let dt = match last_ms {
                Some(prev) => (now_ms - prev) * 0.001,
                None => 0.0,
            };
            last_ms = Some(now_ms);
            tick(dt);

            if let Some(cb) = f.borrow().as_ref() {
                let _ = win.request_animation_frame(cb.as_ref().unchecked_ref());
            }
        }));

        if let Some(cb) = g.borrow().as_ref() {
            let _ = self.window.request_animation_frame(cb.as_ref().unchecked_ref());
        }
    }
}

impl Widget for Page {
    fn root(&self) -> &Element {
        &self.content
    }
}
