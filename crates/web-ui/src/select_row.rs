use std::fmt::Display;

use wasm_bindgen::{JsCast, JsValue};
use web_sys::{Document, Element, HtmlSelectElement};

use crate::{add_div, add_span, bind_event};

pub struct SelectRow {
    select: HtmlSelectElement,
}

impl SelectRow {
    pub fn mount<T: Display>(
        doc: &Document,
        parent: &Element,
        label: &str,
        label_class: &str,
        options: &[T],
        initial_idx: usize,
        mut on_select: impl FnMut(usize) + 'static,
    ) -> Result<Self, JsValue> {
        let wrap = add_div(doc, parent, "slider")?;
        add_span(doc, &wrap, label_class, label)?;

        let select: HtmlSelectElement = doc.create_element("select")?.dyn_into()?;
        select.set_class_name("patch-type-select");

        for (idx, item) in options.iter().enumerate() {
            let opt = doc.create_element("option")?;
            opt.set_attribute("value", &idx.to_string())?;
            opt.set_text_content(Some(&item.to_string()));
            if idx == initial_idx {
                opt.set_attribute("selected", "selected")?;
            }
            select.append_child(&opt)?;
        }

        let select_cb = select.clone();
        bind_event(&select, "change", move || {
            if let Ok(idx) = select_cb.value().parse::<usize>() {
                on_select(idx);
            }
        })?;

        wrap.append_child(&select)?;
        Ok(Self { select })
    }

    /// Convenience wrapper for `Copy` enums/slices (like `HarmonicInterval::ALL`)
    /// that resolves the selected item `T` directly.
    pub fn mount_items<T: Copy + PartialEq + Display + 'static>(
        doc: &Document,
        parent: &Element,
        label: &str,
        label_class: &str,
        items: &'static [T],
        initial: T,
        mut on_item: impl FnMut(T) + 'static,
    ) -> Result<Self, JsValue> {
        let init_idx = items.iter().position(|&x| x == initial).unwrap_or(0);
        Self::mount(doc, parent, label, label_class, items, init_idx, move |idx| {
            if let Some(&item) = items.get(idx) {
                on_item(item);
            }
        })
    }

    pub fn selected_index(&self) -> usize {
        self.select.value().parse::<usize>().unwrap_or(0)
    }

    pub fn set_index(&self, idx: usize) {
        self.select.set_value(&idx.to_string());
    }
}
