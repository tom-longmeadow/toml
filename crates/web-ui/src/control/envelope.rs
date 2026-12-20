use std::cell::RefCell;
use std::rc::Rc;

use tl_audio::{AdParams, AdsrParams, ArParams, DahdsrParams, EnvelopeKind, EnvelopeParams};
use tl_wgpu::{AdsrRenderer, WgpuDevice};
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{Document, Element, HtmlInputElement};

use crate::{
    FieldDef, FieldGroup, GpuCanvas, SelectRow, SelectSpec, Store, ValueWidget, Widget, add_div,
    add_heading, add_span, bind_event,
};

// --- Envelope Variant Type Aliases & Field Descriptors ---

const DEFAULT_MAX_SEC: f32 = 2.0;
const MIN_MAX_SEC: f32 = 0.05;
const MAX_MAX_SEC: f32 = 120.0;

pub type AdsrWidget = FieldGroup<AdsrParams, 4>;
pub type AdWidget = FieldGroup<AdParams, 2>;
pub type ArWidget = FieldGroup<ArParams, 2>;
pub type DahdsrWidget = FieldGroup<DahdsrParams, 6>;

const ADSR_FIELDS: [FieldDef<AdsrParams>; 4] = [
    FieldDef::slider("Attack", DEFAULT_MAX_SEC, "s", |p| p.attack_sec, |p, v| p.attack_sec = v),
    FieldDef::slider("Decay", DEFAULT_MAX_SEC, "s", |p| p.decay_sec, |p, v| p.decay_sec = v),
    FieldDef::slider("Sustain", 1.0, "", |p| p.sustain_level, |p, v| p.sustain_level = v),
    FieldDef::slider("Release", DEFAULT_MAX_SEC, "s", |p| p.release_sec, |p, v| p.release_sec = v),
];

const AD_FIELDS: [FieldDef<AdParams>; 2] = [
    FieldDef::slider("Attack", DEFAULT_MAX_SEC, "s", |p| p.attack_sec, |p, v| p.attack_sec = v),
    FieldDef::slider("Decay", DEFAULT_MAX_SEC, "s", |p| p.decay_sec, |p, v| p.decay_sec = v),
];

const AR_FIELDS: [FieldDef<ArParams>; 2] = [
    FieldDef::slider("Attack", DEFAULT_MAX_SEC, "s", |p| p.attack_sec, |p, v| p.attack_sec = v),
    FieldDef::slider("Release", DEFAULT_MAX_SEC, "s", |p| p.release_sec, |p, v| p.release_sec = v),
];

const DAHDSR_FIELDS: [FieldDef<DahdsrParams>; 6] = [
    FieldDef::slider("Delay", DEFAULT_MAX_SEC, "s", |p| p.delay_sec, |p, v| p.delay_sec = v),
    FieldDef::slider("Attack", DEFAULT_MAX_SEC, "s", |p| p.attack_sec, |p, v| p.attack_sec = v),
    FieldDef::slider("Hold", DEFAULT_MAX_SEC, "s", |p| p.hold_sec, |p, v| p.hold_sec = v),
    FieldDef::slider("Decay", DEFAULT_MAX_SEC, "s", |p| p.decay_sec, |p, v| p.decay_sec = v),
    FieldDef::slider("Sustain", 1.0, "", |p| p.sustain_level, |p, v| p.sustain_level = v),
    FieldDef::slider("Release", DEFAULT_MAX_SEC, "s", |p| p.release_sec, |p, v| p.release_sec = v),
];

// --- Main Envelope Switcher Widget ---

pub struct EnvelopeWidget {
    root: Element,
    pub store: Store<EnvelopeParams>,
    kind_select: SelectRow,
    max_input: HtmlInputElement,
    adsr: Rc<AdsrWidget>,
    ad: Rc<AdWidget>,
    ar: Rc<ArWidget>,
    dahdsr: Rc<DahdsrWidget>,
}

impl EnvelopeWidget {
    pub fn mount(
        doc: &Document,
        parent: &Element,
        gpu: &Rc<WgpuDevice>,
        title: &str,
        initial: EnvelopeParams,
        mut on_change: impl FnMut(EnvelopeParams) + 'static,
    ) -> Result<Self, JsValue> {
        let root = add_div(doc, parent, "adsr-widget")?;

        let header = add_div(doc, &root, "env-header")?;
        add_heading(doc, &header, "h3", title)?;
        let header_controls = add_div(doc, &header, "env-header-controls")?;

        let store = Store::new(initial);

        // 1. GPU curve preview (automatically redraws whenever `store` updates)
        let canvas = GpuCanvas::mount(doc, &root, gpu, 200, 64)?;
        let renderer = Rc::new(RefCell::new(AdsrRenderer::new(
            &gpu.device,
            canvas.surface.format(),
        )));

        store.subscribe(move |params| {
            let d = params.to_dahdsr();
            renderer.borrow_mut().update(
                &canvas.gpu.queue,
                d.delay_sec + d.attack_sec,
                d.hold_sec + d.decay_sec,
                d.sustain_level,
                d.release_sec,
            );
            canvas.surface.render_frame(&canvas.gpu, |pass| {
                renderer.borrow().render(pass);
            });
            on_change(*params);
        });

        // 2. Variant Parameter Panels
        let (init_adsr, init_ad, init_ar, init_dahdsr) = seed_variants(initial);

        let adsr = mount_variant(doc, &root, init_adsr, ADSR_FIELDS, EnvelopeParams::Adsr, &store)?;
        let ad = mount_variant(doc, &root, init_ad, AD_FIELDS, EnvelopeParams::Ad, &store)?;
        let ar = mount_variant(doc, &root, init_ar, AR_FIELDS, EnvelopeParams::Ar, &store)?;
        let dahdsr = mount_variant(doc, &root, init_dahdsr, DAHDSR_FIELDS, EnvelopeParams::Dahdsr, &store)?;

        // 3. Header Controls: Max Time Numeric Field + Envelope Type Dropdown
        let initial_max = longest_stage(initial).max(DEFAULT_MAX_SEC);

        let max_wrap = add_div(doc, &header_controls, "tl-select-row")?;
        add_span(doc, &max_wrap, "tl-select-label", "Slider Max")?;

        let max_input: HtmlInputElement = doc.create_element("input")?.dyn_into()?;
        max_input.set_type("number");
        max_input.set_class_name("tl-slider-num");
        max_input.set_min(&MIN_MAX_SEC.to_string());
        max_input.set_max(&MAX_MAX_SEC.to_string());
        max_input.set_step("any");
        max_input.set_value(&format_max_sec(initial_max));
        max_wrap.append_child(&max_input)?;
        add_span(doc, &max_wrap, "tl-select-label", "s")?;

        apply_max_sec(initial_max, &adsr, &ad, &ar, &dahdsr);

        {
            let max_cb = max_input.clone();
            let adsr = Rc::clone(&adsr);
            let ad = Rc::clone(&ad);
            let ar = Rc::clone(&ar);
            let dahdsr = Rc::clone(&dahdsr);

            bind_event(&max_input, "change", move || {
                let max_sec = max_cb
                    .value()
                    .parse::<f32>()
                    .unwrap_or(DEFAULT_MAX_SEC)
                    .clamp(MIN_MAX_SEC, MAX_MAX_SEC);
                max_cb.set_value(&format_max_sec(max_sec));
                apply_max_sec(max_sec, &adsr, &ad, &ar, &dahdsr);
            })?;
        }

        let kind_select = {
            let store = store.clone();
            let adsr = Rc::clone(&adsr);
            let ad = Rc::clone(&ad);
            let ar = Rc::clone(&ar);
            let dahdsr = Rc::clone(&dahdsr);

            SelectRow::mount_items_with(
                doc,
                &header_controls,
                SelectSpec::new("Type"),
                &EnvelopeKind::ALL,

                |k| k.label(),
                initial.kind(),
                move |kind| {
                    let next = match kind {
                        EnvelopeKind::Adsr => EnvelopeParams::Adsr(*adsr.state.borrow()),
                        EnvelopeKind::Ad => EnvelopeParams::Ad(*ad.state.borrow()),
                        EnvelopeKind::Ar => EnvelopeParams::Ar(*ar.state.borrow()),
                        EnvelopeKind::Dahdsr => EnvelopeParams::Dahdsr(*dahdsr.state.borrow()),
                    };
                    sync_visibility(kind, &adsr, &ad, &ar, &dahdsr);
                    store.set(next);
                },
            )?
        };

        sync_visibility(initial.kind(), &adsr, &ad, &ar, &dahdsr);

        Ok(Self {
            root,
            store,
            kind_select,
            max_input,
            adsr,
            ad,
            ar,
            dahdsr,
        })
    }
}

impl Widget for EnvelopeWidget {
    fn root(&self) -> &Element {
        &self.root
    }
}

impl ValueWidget<EnvelopeParams> for EnvelopeWidget {
    fn set_value(&self, params: EnvelopeParams) {
        let cur_max = self
            .max_input
            .value()
            .parse::<f32>()
            .unwrap_or(DEFAULT_MAX_SEC);
        let needed_max = longest_stage(params).clamp(MIN_MAX_SEC, MAX_MAX_SEC);
        if needed_max > cur_max {
            self.max_input.set_value(&format_max_sec(needed_max));
            apply_max_sec(needed_max, &self.adsr, &self.ad, &self.ar, &self.dahdsr);
        }

        match params {
            EnvelopeParams::Adsr(p) => self.adsr.set_value(p),
            EnvelopeParams::Ad(p) => self.ad.set_value(p),
            EnvelopeParams::Ar(p) => self.ar.set_value(p),
            EnvelopeParams::Dahdsr(p) => self.dahdsr.set_value(p),
        }
        let idx = EnvelopeKind::ALL
            .iter()
            .position(|&k| k == params.kind())
            .unwrap_or(0);
        self.kind_select.set_value(idx);
        sync_visibility(params.kind(), &self.adsr, &self.ad, &self.ar, &self.dahdsr);
        self.store.set(params);
    }
}

fn format_max_sec(v: f32) -> String {
    if v.fract().abs() < 0.005 {
        format!("{v:.0}")
    } else {
        format!("{v:.2}")
    }
}

fn apply_max_sec(
    max_sec: f32,
    adsr: &AdsrWidget,
    ad: &AdWidget,
    ar: &ArWidget,
    dahdsr: &DahdsrWidget,
) {
    // ADSR: A(0), D(1), R(3) — skip S(2)
    for i in [0, 1, 3] {
        adsr.set_field_max(i, max_sec);
    }
    // AD: A(0), D(1)
    for i in [0, 1] {
        ad.set_field_max(i, max_sec);
    }
    // AR: A(0), R(1)
    for i in [0, 1] {
        ar.set_field_max(i, max_sec);
    }
    // DAHDSR: Delay(0), A(1), H(2), D(3), R(5) — skip S(4)
    for i in [0, 1, 2, 3, 5] {
        dahdsr.set_field_max(i, max_sec);
    }
}

fn longest_stage(params: EnvelopeParams) -> f32 {
    let d = params.to_dahdsr();
    d.delay_sec
        .max(d.attack_sec)
        .max(d.hold_sec)
        .max(d.decay_sec)
        .max(d.release_sec)
}

fn sync_visibility(
    active: EnvelopeKind,
    adsr: &AdsrWidget,
    ad: &AdWidget,
    ar: &ArWidget,
    dahdsr: &DahdsrWidget,
) {
    adsr.set_visible(active == EnvelopeKind::Adsr);
    ad.set_visible(active == EnvelopeKind::Ad);
    ar.set_visible(active == EnvelopeKind::Ar);
    dahdsr.set_visible(active == EnvelopeKind::Dahdsr);
}
fn mount_variant<T: Copy + 'static, const N: usize>(
    doc: &Document,
    parent: &Element,
    initial: T,
    defs: [FieldDef<T>; N],
    wrap: fn(T) -> EnvelopeParams,
    store: &Store<EnvelopeParams>,
) -> Result<Rc<FieldGroup<T, N>>, JsValue> {
    let store = store.clone();
    Ok(Rc::new(FieldGroup::mount(
        doc,
        parent,
        "adsr-sliders",
        "adsr-label",
        initial,
        defs,
        move |p| store.set(wrap(p)),
    )?))
}

fn seed_variants(initial: EnvelopeParams) -> (AdsrParams, AdParams, ArParams, DahdsrParams) {
    let mut adsr = AdsrParams::default();
    let mut ad = AdParams::default();
    let mut ar = ArParams::default();
    let mut dahdsr = DahdsrParams::default();

    match initial {
        EnvelopeParams::Adsr(p) => adsr = p,
        EnvelopeParams::Ad(p) => ad = p,
        EnvelopeParams::Ar(p) => ar = p,
        EnvelopeParams::Dahdsr(p) => dahdsr = p,
    }
    (adsr, ad, ar, dahdsr)
}
