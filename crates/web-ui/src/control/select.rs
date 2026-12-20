use std::cell::{Cell, RefCell};
use std::fmt::Display;
use std::rc::Rc;

use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{Document, Element, Event, HtmlButtonElement, Node};

use crate::{ValueWidget, Widget, add_div, add_span, bind_event};

#[derive(Clone, Copy, Debug)]
pub struct SelectSpec<'a> {
    pub label: &'a str,
    pub row_class: &'a str,
    pub label_class: &'a str,
    pub select_class: &'a str,
    pub menu_class: &'a str,
}

impl<'a> SelectSpec<'a> {
    pub const fn new(label: &'a str) -> Self {
        Self {
            label,
            row_class: "tl-select-row",
            label_class: "tl-select-label",
            select_class: "tl-select",
            menu_class: "tl-dropdown-menu",
        }
    }

    pub const fn with_menu_class(mut self, menu_class: &'a str) -> Self {
        self.menu_class = menu_class;
        self
    }
}

pub struct SelectRow {
    root: Element,
    trigger_label: Element,
    items: Vec<HtmlButtonElement>,
    labels: Vec<String>,
    selected: Rc<Cell<usize>>,
    _outside_click: Option<Closure<dyn FnMut(Event)>>,
}

impl SelectRow {
    pub fn mount_with<T>(
        doc: &Document,
        parent: &Element,
        spec: SelectSpec<'_>,
        options: &[T],
        label_of: impl Fn(&T) -> &str,
        initial_idx: usize,
        on_select: impl FnMut(usize) + 'static,
    ) -> Result<Self, JsValue> {
        let root = add_div(doc, parent, spec.row_class)?;
        if !spec.label.is_empty() {
            add_span(doc, &root, spec.label_class, spec.label)?;
        }

        let wrap = add_div(doc, &root, "tl-dropdown")?;

        let labels: Vec<String> = options.iter().map(|o| label_of(o).to_string()).collect();
        let selected = Rc::new(Cell::new(initial_idx));

        // Trigger button
        let trigger: HtmlButtonElement = doc.create_element("button")?.dyn_into()?;
        trigger.set_type("button");
        trigger.set_class_name(spec.select_class);

        let initial_text = labels.get(initial_idx).map(String::as_str).unwrap_or("");
        let trigger_label = add_span(doc, &trigger, "tl-select-val", initial_text)?;
        add_span(doc, &trigger, "tl-select-arrow", "▾")?;
        wrap.append_child(&trigger)?;

        // Dropdown menu
        let menu = add_div(doc, &wrap, spec.menu_class)?;
        menu.set_attribute("hidden", "")?;

        let on_select = Rc::new(RefCell::new(on_select));
        let mut items = Vec::with_capacity(labels.len());

        for (idx, text) in labels.iter().enumerate() {
            let item: HtmlButtonElement = doc.create_element("button")?.dyn_into()?;
            item.set_type("button");
            item.set_class_name(if idx == initial_idx {
                "tl-dropdown-item is-active"
            } else {
                "tl-dropdown-item"
            });

            // Split "num/den Name" on the first space so fractions align in a fixed-width column
            if let Some((ratio_part, name_part)) = text.split_once(' ') {
                add_span(doc, &item, "tl-dropdown-ratio", ratio_part)?;
                add_span(doc, &item, "tl-dropdown-name", name_part)?;
            } else {
                item.set_text_content(Some(text));
            }

            menu.append_child(&item)?;
            items.push(item);
        }

        // Toggle open/close on trigger click
        {
            let menu_cb = menu.clone();
            let trigger_cb = trigger.clone();
            let select_class = spec.select_class.to_string();
            let open_class = format!("{} is-open", spec.select_class);
            bind_event(&trigger, "click", move || {
                let is_open = !menu_cb.has_attribute("hidden");
                if is_open {
                    let _ = menu_cb.set_attribute("hidden", "");
                    trigger_cb.set_class_name(&select_class);
                } else {
                    let _ = menu_cb.remove_attribute("hidden");
                    trigger_cb.set_class_name(&open_class);
                }
            })?;
        }

        // Close menu when clicking anywhere outside `wrap`
        let outside_click = {
            let wrap_node: Node = wrap.clone().into();
            let menu_cb = menu.clone();
            let trigger_cb = trigger.clone();
            let select_class = spec.select_class.to_string();
            let cb = Closure::<dyn FnMut(Event)>::new(move |ev: Event| {
                if menu_cb.has_attribute("hidden") {
                    return;
                }
                let clicked_inside = ev
                    .target()
                    .and_then(|t| t.dyn_into::<Node>().ok())
                    .map(|n| wrap_node.contains(Some(&n)))
                    .unwrap_or(false);
                if !clicked_inside {
                    let _ = menu_cb.set_attribute("hidden", "");
                    trigger_cb.set_class_name(&select_class);
                }
            });
            doc.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref())?;
            Some(cb)
        };

        // Wire option clicks
        let items_rc = Rc::new(items.clone());
        for (idx, item) in items.iter().enumerate() {
            let text = labels[idx].clone();
            let trigger_label_cb = trigger_label.clone();
            let trigger_cb = trigger.clone();
            let menu_cb = menu.clone();
            let selected_cb = Rc::clone(&selected);
            let items_cb = Rc::clone(&items_rc);
            let on_select_cb = Rc::clone(&on_select);
            let select_class = spec.select_class.to_string();

            bind_event(item, "click", move || {
                selected_cb.set(idx);
                trigger_label_cb.set_text_content(Some(&text));
                for (i, btn) in items_cb.iter().enumerate() {
                    btn.set_class_name(if i == idx {
                        "tl-dropdown-item is-active"
                    } else {
                        "tl-dropdown-item"
                    });
                }
                let _ = menu_cb.set_attribute("hidden", "");
                trigger_cb.set_class_name(&select_class);
                (on_select_cb.borrow_mut())(idx);
            })?;
        }

        Ok(Self {
            root,
            trigger_label,
            items,
            labels,
            selected,
            _outside_click: outside_click,
        })
    }

    pub fn mount<T: Display>(
        doc: &Document,
        parent: &Element,
        spec: SelectSpec<'_>,
        options: &[T],
        initial_idx: usize,
        on_select: impl FnMut(usize) + 'static,
    ) -> Result<Self, JsValue> {
        let labels: Vec<String> = options.iter().map(ToString::to_string).collect();
        Self::mount_with(doc, parent, spec, &labels, |s| s.as_str(), initial_idx, on_select)
    }

    pub fn mount_items<T: Copy + PartialEq + Display + 'static>(
        doc: &Document,
        parent: &Element,
        spec: SelectSpec<'_>,
        items: &'static [T],
        initial: T,
        mut on_item: impl FnMut(T) + 'static,
    ) -> Result<Self, JsValue> {
        let init_idx = items.iter().position(|&x| x == initial).unwrap_or(0);
        Self::mount(doc, parent, spec, items, init_idx, move |idx| {
            if let Some(&item) = items.get(idx) {
                on_item(item);
            }
        })
    }

    pub fn mount_items_with<T: Copy + PartialEq + 'static>(
        doc: &Document,
        parent: &Element,
        spec: SelectSpec<'_>,
        items: &'static [T],
        label_of: impl Fn(&T) -> &str,
        initial: T,
        mut on_item: impl FnMut(T) + 'static,
    ) -> Result<Self, JsValue> {
        let init_idx = items.iter().position(|&x| x == initial).unwrap_or(0);
        Self::mount_with(doc, parent, spec, items, label_of, init_idx, move |idx| {
            if let Some(&item) = items.get(idx) {
                on_item(item);
            }
        })
    }

    pub fn mount_field<T: Copy + 'static>(
        doc: &Document,
        parent: &Element,
        spec: SelectSpec<'_>,
        options: &[&str],
        initial_idx: usize,
        state: &Rc<RefCell<T>>,
        on_change: &Rc<RefCell<dyn FnMut(T)>>,
        setter: fn(&mut T, usize),
    ) -> Result<Self, JsValue> {
        let state = Rc::clone(state);
        let on_change = Rc::clone(on_change);
        Self::mount_with(doc, parent, spec, options, |s| s, initial_idx, move |idx| {
            let updated = {
                let mut p = state.borrow_mut();
                setter(&mut p, idx);
                *p
            };
            (on_change.borrow_mut())(updated);
        })
    }

    pub fn selected_index(&self) -> usize {
        self.selected.get()
    }
}

impl Widget for SelectRow {
    fn root(&self) -> &Element {
        &self.root
    }
}

impl ValueWidget<usize> for SelectRow {
    fn set_value(&self, idx: usize) {
        self.selected.set(idx);
        if let Some(text) = self.labels.get(idx) {
            self.trigger_label.set_text_content(Some(text));
        }
        for (i, btn) in self.items.iter().enumerate() {
            btn.set_class_name(if i == idx {
                "tl-dropdown-item is-active"
            } else {
                "tl-dropdown-item"
            });
        }
    }
}
