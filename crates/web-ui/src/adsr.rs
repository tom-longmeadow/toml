use std::cell::RefCell;
use std::rc::Rc;

use tl_audio::AdsrParams;
use tl_wgpu::{AdsrRenderer, WgpuDevice};
use wasm_bindgen::JsValue;
use web_sys::{Document, Element};

use crate::{NumSlider, NumSliderSpec, add_canvas, add_div, add_heading};

pub struct AdsrWidget {
    pub state: Rc<RefCell<AdsrParams>>,
    attack: NumSlider,
    decay: NumSlider,
    sustain: NumSlider,
    release: NumSlider,
    redraw: Rc<dyn Fn()>,
}

impl AdsrWidget {
    pub fn mount(
        doc: &Document,
        parent: &Element,
        gpu: &Rc<WgpuDevice>,
        title: &str,
        initial: AdsrParams,
        on_change: impl FnMut(AdsrParams) + 'static,
    ) -> Result<Self, JsValue> {
        let root = add_div(doc, parent, "adsr-widget")?;
        add_heading(doc, &root, "h3", title)?;

        let canvas = add_canvas(doc, &root, 200, 64)?;
        let surface = gpu
            .create_surface(canvas)
            .map_err(|e| JsValue::from_str(&e))?;

        let state = Rc::new(RefCell::new(initial));
        let on_change: Rc<RefCell<dyn FnMut(AdsrParams)>> = Rc::new(RefCell::new(on_change));
        let renderer = Rc::new(RefCell::new(AdsrRenderer::new(
            &gpu.device,
            surface.format(),
        )));

        let redraw: Rc<dyn Fn()> = {
            let gpu = Rc::clone(gpu);
            let state = Rc::clone(&state);
            let renderer = Rc::clone(&renderer);
            Rc::new(move || {
                let p = *state.borrow();
                renderer.borrow_mut().update(
                    &gpu.queue,
                    p.attack_sec,
                    p.decay_sec,
                    p.sustain_level,
                    p.release_sec,
                );
                surface.render_frame(&gpu, |pass| {
                    renderer.borrow().render(pass);
                });
            })
        };

        redraw();

        let sliders_wrap = add_div(doc, &root, "adsr-sliders")?;

                let bind_field = |label: &str,
                          max: f32,
                          val: f32,
                          unit: &str,
                          setter: fn(&mut AdsrParams, f32)|
         -> Result<NumSlider, JsValue> {
            let state = Rc::clone(&state);
            let on_change = Rc::clone(&on_change);
            let redraw = Rc::clone(&redraw);
            NumSlider::mount(
                doc,
                &sliders_wrap,
                NumSliderSpec {
                    label,
                    label_class: "adsr-label",
                    min: 0.0,
                    max,
                    step: 0.01,
                    initial: val,
                    unit,
                },
                move |v| {
                    let updated = {
                        let mut p = state.borrow_mut();
                        setter(&mut p, v);
                        *p
                    };
                    redraw();
                    (on_change.borrow_mut())(updated);
                },
            )
        };


        let attack = bind_field("A", 2.0, initial.attack_sec, "s", |p, v| p.attack_sec = v)?;
        let decay = bind_field("D", 4.0, initial.decay_sec, "s", |p, v| p.decay_sec = v)?;
        let sustain = bind_field("S", 1.0, initial.sustain_level, "", |p, v| {
            p.sustain_level = v
        })?;
        let release = bind_field("R", 4.0, initial.release_sec, "s", |p, v| {
            p.release_sec = v
        })?;

        Ok(Self {
            state,
            attack,
            decay,
            sustain,
            release,
            redraw,
        })
    }

    pub fn set_params(&self, params: AdsrParams) {
        *self.state.borrow_mut() = params;
        self.attack.set_value(params.attack_sec);
        self.decay.set_value(params.decay_sec);
        self.sustain.set_value(params.sustain_level);
        self.release.set_value(params.release_sec);
        (self.redraw)();
    }
}
