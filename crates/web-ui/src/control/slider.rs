use std::cell::{Cell, RefCell};
use std::rc::Rc;

use wasm_bindgen::{JsCast, JsValue};
use web_sys::{Document, Element, HtmlInputElement};

use crate::{ValueWidget, Widget, add_div, add_span, bind_event};

#[derive(Clone, Copy, Debug)]
pub struct NumSliderSpec<'a> {
    pub label: &'a str,
    pub label_class: &'a str,
    pub min: f32,
    pub max: f32,
    pub step: f32,
    pub initial: f32,
    pub unit: &'a str,
    /// When `false`, renders a static text readout `<span>` instead of an `<input type="number">`.
    pub editable_num: bool,
    /// Decimal places for display formatting (default `2`).
    pub precision: usize,
}

impl<'a> NumSliderSpec<'a> {
    pub const fn new(label: &'a str, min: f32, max: f32, initial: f32, unit: &'a str) -> Self {
        Self {
            label,
            label_class: "tl-slider-label",
            min,
            max,
            step: 0.01,
            initial,
            unit,
            editable_num: true,
            precision: 2,
        }
    }
}

enum ValueDisplay {
    Input(HtmlInputElement),
    Readout(Element, String),
}

pub struct NumSlider {
    root: Element,
    slider: HtmlInputElement,
    display: ValueDisplay,
    min: f32,
    max: Rc<Cell<f32>>,
    precision: usize,
}

impl NumSlider {
    pub fn mount(
        doc: &Document,
        parent: &Element,
        spec: NumSliderSpec<'_>,
        mut on_val: impl FnMut(f32) + 'static,
    ) -> Result<Self, JsValue> {
        let root = add_div(doc, parent, "tl-slider")?;
        add_span(doc, &root, spec.label_class, spec.label)?;

        let prec = spec.precision;
        let formatted_init = format!("{:.*}", prec, spec.initial);

        let slider = make_input(
            doc,
            "range",
            "tl-slider-range",
            spec.min,
            spec.max,
            &spec.step.to_string(),
            &formatted_init,
        )?;
        root.append_child(&slider)?;

        let display = if spec.editable_num {
            let number = make_input(
                doc,
                "number",
                "tl-slider-num",
                spec.min,
                spec.max,
                "any",
                &formatted_init,
            )?;
            root.append_child(&number)?;
            // Always render the unit spacer so number boxes align even when `unit` is empty
            add_span(doc, &root, "tl-slider-unit", spec.unit)?;
            ValueDisplay::Input(number)
        } else {
            let text = format_readout(spec.initial, prec, spec.unit);
            let span = add_span(doc, &root, "tl-slider-val", &text)?;
            ValueDisplay::Readout(span, spec.unit.to_string())
        };

        let min = spec.min;
        let max = Rc::new(Cell::new(spec.max));
        let fallback = spec.initial;

        // Shared sync closure for range input and optional number input
        let sync_dom: Rc<dyn Fn(f32, bool)> = match &display {
            ValueDisplay::Input(num) => {
                let s_el = slider.clone();
                let n_el = num.clone();
                Rc::new(move |clamped: f32, snap_num: bool| {
                    let s = format!("{clamped:.*}", prec);
                    s_el.set_value(&s);
                    if snap_num {
                        n_el.set_value(&s);
                    }
                })
            }
            ValueDisplay::Readout(span, unit) => {
                let s_el = slider.clone();
                let sp_el = span.clone();
                let u = unit.clone();
                Rc::new(move |clamped: f32, _| {
                    s_el.set_value(&format!("{clamped:.*}", prec));
                    sp_el.set_text_content(Some(&format_readout(clamped, prec, &u)));
                })
            }
        };

        let apply = {
            let max = Rc::clone(&max);
            Rc::new(RefCell::new(move |raw: f32, snap_num: bool| {
                let clamped = raw.clamp(min, max.get());
                sync_dom(clamped, snap_num);
                on_val(clamped);
            }))
        };

        {
            let slider_cb = slider.clone();
            let apply_s = Rc::clone(&apply);
            bind_event(&slider, "input", move || {
                if let Ok(v) = slider_cb.value().parse::<f32>() {
                    (apply_s.borrow_mut())(v, true);
                }
            })?;
        }

        if let ValueDisplay::Input(number) = &display {
            let number_cb = number.clone();
            let apply_n = Rc::clone(&apply);
            bind_event(number, "change", move || {
                let v = number_cb.value().parse::<f32>().unwrap_or(fallback);
                (apply_n.borrow_mut())(v, false);
            })?;
        }

        Ok(Self {
            root,
            slider,
            display,
            min,
            max,
            precision: prec,
        })
    }

    pub fn mount_field<T: Copy + 'static>(
        doc: &Document,
        parent: &Element,
        spec: NumSliderSpec<'_>,
        state: &Rc<RefCell<T>>,
        on_change: &Rc<RefCell<dyn FnMut(T)>>,
        setter: fn(&mut T, f32),
    ) -> Result<Self, JsValue> {
        let state = Rc::clone(state);
        let on_change = Rc::clone(on_change);
        Self::mount(doc, parent, spec, move |v| {
            let updated = {
                let mut p = state.borrow_mut();
                setter(&mut p, v);
                *p
            };
            (on_change.borrow_mut())(updated);
        })
    }

    pub fn set_max(&self, new_max: f32) {
        self.max.set(new_max);
        let max_str = new_max.to_string();
        self.slider.set_max(&max_str);
        if let ValueDisplay::Input(num) = &self.display {
            num.set_max(&max_str);
        }
        // Clamp current value if it exceeds the new max
        let cur = self.value();
        if cur > new_max {
            self.set_value(new_max);
        }
    }

    pub fn value(&self) -> f32 {
        self.slider.value().parse::<f32>().unwrap_or(self.min)
    }
}

impl Widget for NumSlider {
    fn root(&self) -> &Element {
        &self.root
    }
}

impl ValueWidget<f32> for NumSlider {
    fn set_value(&self, val: f32) {
        let clamped = val.clamp(self.min, self.max.get());
        let s = format!("{clamped:.*}", self.precision);
        self.slider.set_value(&s);
        match &self.display {
            ValueDisplay::Input(num) => num.set_value(&s),
            ValueDisplay::Readout(span, unit) => {
                span.set_text_content(Some(&format_readout(clamped, self.precision, unit)));
            }
        }
    }
}

fn format_readout(val: f32, precision: usize, unit: &str) -> String {
    if unit.is_empty() {
        format!("{val:.*}", precision)
    } else {
        format!("{val:.*} {unit}", precision)
    }
}

fn make_input(
    doc: &Document,
    kind: &str,
    class: &str,
    min: f32,
    max: f32,
    step: &str,
    value: &str,
) -> Result<HtmlInputElement, JsValue> {
    let input: HtmlInputElement = doc.create_element("input")?.dyn_into()?;
    input.set_type(kind);
    if !class.is_empty() {
        input.set_class_name(class);
    }
    input.set_min(&min.to_string());
    input.set_max(&max.to_string());
    input.set_step(step);
    input.set_value(value);
    Ok(input)
}

