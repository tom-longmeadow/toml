use std::cell::RefCell;
use std::rc::Rc;

use wasm_bindgen::{JsCast, JsValue};
use web_sys::{Document, Element, HtmlInputElement};

use crate::{add_div, add_span, bind_event};

#[derive(Clone, Copy, Debug)]
pub struct NumSliderSpec<'a> {
    pub label: &'a str,
    pub label_class: &'a str,
    pub min: f32,
    pub max: f32,
    pub step: f32,
    pub initial: f32,
    pub unit: &'a str,
}

pub struct NumSlider {
    slider: HtmlInputElement,
    number: HtmlInputElement,
    min: f32,
    max: f32,
}

impl NumSlider {
    pub fn mount(
        doc: &Document,
        parent: &Element,
        spec: NumSliderSpec<'_>,
        mut on_val: impl FnMut(f32) + 'static,
    ) -> Result<Self, JsValue> {
        let wrap = add_div(doc, parent, "slider")?;
        add_span(doc, &wrap, spec.label_class, spec.label)?;

        let formatted_init = format!("{:.2}", spec.initial);

        let slider = make_input(doc, "range", "", spec.min, spec.max, &spec.step.to_string(), &formatted_init)?;
        let number = make_input(doc, "number", "adsr-num", spec.min, spec.max, "any", &formatted_init)?;

        wrap.append_child(&slider)?;
        wrap.append_child(&number)?;
        add_span(doc, &wrap, "adsr-unit", spec.unit)?;

        let min = spec.min;
        let max = spec.max;
        let fallback = spec.initial;

        let apply = Rc::new(RefCell::new({
            let slider = slider.clone();
            let number = number.clone();
            move |raw: f32, snap: bool| {
                let clamped = raw.clamp(min, max);
                if snap {
                    let s = format!("{clamped:.2}");
                    slider.set_value(&s);
                    number.set_value(&s);
                } else {
                    slider.set_value(&clamped.to_string());
                }
                on_val(clamped);
            }
        }));

        {
            let slider_cb = slider.clone();
            let apply_s = Rc::clone(&apply);
            bind_event(&slider, "input", move || {
                if let Ok(v) = slider_cb.value().parse::<f32>() {
                    (apply_s.borrow_mut())(v, true);
                }
            })?;
        }

        {
            let number_cb = number.clone();
            let apply_n = Rc::clone(&apply);
            bind_event(&number, "change", move || {
                let v = number_cb.value().parse::<f32>().unwrap_or(fallback);
                (apply_n.borrow_mut())(v, false);
            })?;
        }

        Ok(Self {
            slider,
            number,
            min,
            max,
        })
    }

    pub fn value(&self) -> f32 {
        self.number.value().parse::<f32>().unwrap_or(self.min)
    }

    pub fn set_value(&self, val: f32) {
        let clamped = val.clamp(self.min, self.max);
        let s = format!("{clamped:.2}");
        self.slider.set_value(&s);
        self.number.set_value(&s);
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
