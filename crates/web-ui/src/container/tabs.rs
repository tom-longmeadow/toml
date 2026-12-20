use std::cell::RefCell;
use std::rc::Rc;

use wasm_bindgen::JsValue;
use web_sys::{Document, Element, HtmlButtonElement};

use crate::{ValueWidget, Widget, add_button, add_div};

pub struct Tabs {
    root: Element,
    buttons: Rc<RefCell<Vec<HtmlButtonElement>>>,
    panels: Rc<RefCell<Vec<Box<dyn Widget>>>>,
}

impl Tabs {
    pub fn mount(
        doc: &Document,
        parent: &Element,
        class: &str,
        items: Vec<(&str, Box<dyn Widget>)>,
        initial_idx: usize,
        mut on_select: impl FnMut(usize) + 'static,
    ) -> Result<Self, JsValue> {
        let root = add_div(doc, parent, class)?;
        let bar = add_div(doc, &root, "tl-tab-bar")?;

        let buttons: Rc<RefCell<Vec<HtmlButtonElement>>> = Rc::new(RefCell::new(Vec::new()));
        let panels: Rc<RefCell<Vec<Box<dyn Widget>>>> = Rc::new(RefCell::new(Vec::new()));
        let on_select = Rc::new(RefCell::new(on_select));

        for (idx, (label, panel)) in items.into_iter().enumerate() {
            let is_active = idx == initial_idx;
            panel.set_visible(is_active);
            root.append_child(panel.root())?;

            let btn_class = if is_active { "tl-tab active" } else { "tl-tab" };
            let btns_ref = Rc::clone(&buttons);
            let panels_ref = Rc::clone(&panels);
            let on_sel_ref = Rc::clone(&on_select);

            let btn = add_button(doc, &bar, btn_class, label, move || {
                apply_selection(&btns_ref.borrow(), &panels_ref.borrow(), idx);
                (on_sel_ref.borrow_mut())(idx);
            })?;

            buttons.borrow_mut().push(btn);
            panels.borrow_mut().push(panel);
        }

        Ok(Self {
            root,
            buttons,
            panels,
        })
    }

    pub fn select(&self, idx: usize) {
        apply_selection(&self.buttons.borrow(), &self.panels.borrow(), idx);
    }
}

fn apply_selection(buttons: &[HtmlButtonElement], panels: &[Box<dyn Widget>], active_idx: usize) {
    for (i, b) in buttons.iter().enumerate() {
        b.set_class_name(if i == active_idx { "tl-tab active" } else { "tl-tab" });
    }
    for (i, p) in panels.iter().enumerate() {
        p.set_visible(i == active_idx);
    }
}

impl Widget for Tabs {
    fn root(&self) -> &Element {
        &self.root
    }
}

impl ValueWidget<usize> for Tabs {
    fn set_value(&self, idx: usize) {
        self.select(idx);
    }
}
