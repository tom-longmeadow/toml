use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::OnceLock;

use tl_audio::harmonics::IntervalFamily;
use tl_audio::{EnvelopeParams, HarmonicInterval, Partial, PartialKind};
use tl_wgpu::WgpuDevice;
use wasm_bindgen::JsValue;
use web_sys::{Document, Element};

use crate::{
    EnvelopeWidget, FieldDef, FieldGroup, SelectRow, SelectSpec, Store, ValueWidget, Widget,
    add_div, add_heading, add_span,
};

// --- Partial Variant Parameter Structs & Field Descriptors ---

#[derive(Clone, Copy)]
struct HarmonicFields {
    ratio: f32,
    gain: f32,
}

#[derive(Clone, Copy)]
struct SeriesFields {
    interval: HarmonicInterval,
    octave: u8,
    gain: f32,
}

#[derive(Clone, Copy)]
struct FmFields {
    ratio: f32,
    index: f32,
}

#[derive(Clone, Copy)]
struct NoiseFields {
    gain: f32,
}

type HarmonicGroup = FieldGroup<HarmonicFields, 2>;
type SeriesGroup = FieldGroup<SeriesFields, 1>;
type FmGroup = FieldGroup<FmFields, 2>;
type NoiseGroup = FieldGroup<NoiseFields, 1>;

const HARMONIC_DEFS: [FieldDef<HarmonicFields>; 2] = [
    FieldDef::slider_range("Ratio", 0.25, 16.0, 0.01, "×", |p| p.ratio, |p, v| p.ratio = v),
    FieldDef::slider("Gain", 1.0, "", |p| p.gain, |p, v| p.gain = v),
];

const SERIES_GAIN_DEF: [FieldDef<SeriesFields>; 1] = [
    FieldDef::slider("Gain", 1.0, "", |p| p.gain, |p, v| p.gain = v),
];

const FM_DEFS: [FieldDef<FmFields>; 2] = [
    FieldDef::slider_range("Ratio", 0.25, 16.0, 0.01, "×", |p| p.ratio, |p, v| p.ratio = v),
    FieldDef::slider("Index", 8.0, "", |p| p.index, |p, v| p.index = v),
];

const NOISE_DEFS: [FieldDef<NoiseFields>; 1] = [
    FieldDef::slider("Gain", 1.0, "", |p| p.gain, |p, v| p.gain = v),
];

const OCTAVE_OPTIONS: [&str; 6] = [
    "0 (×1)",
    "+1 (×2)",
    "+2 (×4)",
    "+3 (×8)",
    "+4 (×16)",
    "+5 (×32)",
];

fn interval_index(target: HarmonicInterval) -> usize {
    HarmonicInterval::ALL
        .iter()
        .position(|&x| x == target)
        .unwrap_or(0)
}

fn family_index(target: IntervalFamily) -> usize {
    IntervalFamily::ALL
        .iter()
        .position(|&x| x == target)
        .unwrap_or(0)
}

fn interval_label(iv: &HarmonicInterval) -> &'static str {
    static LABELS: OnceLock<Vec<String>> = OnceLock::new();
    let labels = LABELS.get_or_init(|| {
        HarmonicInterval::ALL
            .iter()
            .map(|item| {
                let (num, den) = item.base_fraction();
                format!("{num}/{den} {}", item.name())
            })
            .collect()
    });
    labels[interval_index(*iv)].as_str()
}

fn format_series_readout(interval: HarmonicInterval, octave: u8) -> String {
    let (num, den) = interval.ratio_fraction(octave);
    let ratio = interval.ratio(octave);
    match interval.harmonic_number(octave) {
        Some(h) => format!("= {num}/{den} ({ratio:.2}× · H{h})"),
        None => format!("= {num}/{den} ({ratio:.2}×)"),
    }
}

/// Two-stage selector: `Family` dropdown (`Unison`, `2nds`, `3rds`, ...) + flex-growing filtered `Interval` dropdown.
struct IntervalCascade {
    family_select: SelectRow,
    variant_slot: Element,
    variant_select: RefCell<SelectRow>,
    on_interval: Rc<RefCell<dyn FnMut(HarmonicInterval)>>,
}

impl IntervalCascade {
    fn mount(
        doc: &Document,
        parent: &Element,
        initial: HarmonicInterval,
        on_interval: impl FnMut(HarmonicInterval) + 'static,
    ) -> Result<Rc<Self>, JsValue> {
        let row = add_div(doc, parent, "tl-select-row tl-series-interval-row")?;
        add_span(doc, &row, "tl-select-label", "Interval")?;

        let on_interval: Rc<RefCell<dyn FnMut(HarmonicInterval)>> =
            Rc::new(RefCell::new(on_interval));

        let init_family = initial.family();
        let variant_slot = add_div(doc, &row, "tl-interval-variant-slot")?;

        let initial_variant = Self::build_variant_select(
            doc,
            &variant_slot,
            init_family,
            initial,
            Rc::clone(&on_interval),
        )?;

        let holder: Rc<RefCell<Option<Rc<Self>>>> = Rc::new(RefCell::new(None));
        let holder_cb = Rc::clone(&holder);
        let doc_cb = doc.clone();

        let family_select = SelectRow::mount_items_with(
            doc,
            &row,
            SelectSpec::new(""),
            IntervalFamily::ALL,
            |fam| fam.label(),
            init_family,
            move |family| {
                if let Some(cascade) = holder_cb.borrow().as_ref() {
                    let chosen = family
                        .intervals()
                        .first()
                        .copied()
                        .unwrap_or(HarmonicInterval::Unison);
                    let _ = cascade.rebuild_variants(&doc_cb, family, chosen);
                    (cascade.on_interval.borrow_mut())(chosen);
                }
            },
        )?;

        // Place `family_select` before `variant_slot` inside `row`
        row.insert_before(family_select.root(), Some(&variant_slot))?;

        let cascade = Rc::new(Self {
            family_select,
            variant_slot,
            variant_select: RefCell::new(initial_variant),
            on_interval,
        });
        *holder.borrow_mut() = Some(Rc::clone(&cascade));

        Ok(cascade)
    }

    fn build_variant_select(
        doc: &Document,
        slot: &Element,
        family: IntervalFamily,
        selected: HarmonicInterval,
        on_interval: Rc<RefCell<dyn FnMut(HarmonicInterval)>>,
    ) -> Result<SelectRow, JsValue> {
        slot.set_inner_html("");
        let items = family.intervals();
        SelectRow::mount_items_with(
            doc,
            slot,
            SelectSpec::new(""),
            items,
            |iv| interval_label(iv),
            selected,
            move |iv| {
                (on_interval.borrow_mut())(iv);
            },
        )
    }

    fn rebuild_variants(
        &self,
        doc: &Document,
        family: IntervalFamily,
        selected: HarmonicInterval,
    ) -> Result<(), JsValue> {
        let next = Self::build_variant_select(
            doc,
            &self.variant_slot,
            family,
            selected,
            Rc::clone(&self.on_interval),
        )?;
        *self.variant_select.borrow_mut() = next;
        Ok(())
    }

    fn set_interval(&self, doc: &Document, interval: HarmonicInterval) {
        let family = interval.family();
        self.family_select.set_value(family_index(family));
        let _ = self.rebuild_variants(doc, family, interval);
    }
}

struct OctaveRow {
    select: SelectRow,
    readout: Element,
}

impl OctaveRow {
    fn mount(
        doc: &Document,
        parent: &Element,
        initial_interval: HarmonicInterval,
        initial_octave: u8,
        mut on_octave: impl FnMut(u8) + 'static,
    ) -> Result<Rc<Self>, JsValue> {
        let row = add_div(doc, parent, "tl-select-row tl-series-octave-row")?;
        let init_oct = initial_octave.min(5);

        let select = SelectRow::mount_with(
            doc,
            &row,
            SelectSpec::new("Octave"),
            &OCTAVE_OPTIONS,
            |s| s,
            init_oct as usize,
            move |idx| {
                on_octave((idx as u8).min(5));
            },
        )?;

        let readout = add_span(
            doc,
            &row,
            "tl-series-readout",
            &format_series_readout(initial_interval, init_oct),
        )?;

        Ok(Rc::new(Self { select, readout }))
    }

    fn update(&self, interval: HarmonicInterval, octave: u8) {
        let oct = octave.min(5);
        self.select.set_value(oct as usize);
        self.readout
            .set_text_content(Some(&format_series_readout(interval, oct)));
    }
}

// --- Main Partial Switcher Widget ---

pub struct PartialWidget {
    doc: Document,
    root: Element,
    pub store: Store<Partial>,
    kind_select: SelectRow,
    harmonic: Rc<HarmonicGroup>,
    series_panel: Element,
    interval_cascade: Rc<IntervalCascade>,
    octave_row: Rc<OctaveRow>,
    series_gain: Rc<SeriesGroup>,
    fm: Rc<FmGroup>,
    noise: Rc<NoiseGroup>,
    envelope: EnvelopeWidget,
    fallback_ratio: Rc<Cell<f32>>,
}

impl PartialWidget {
    pub fn mount(
        doc: &Document,
        parent: &Element,
        gpu: &Rc<WgpuDevice>,
        title: &str,
        initial: Partial,
        fallback_ratio: f32,
        mut on_change: impl FnMut(Partial) + 'static,
    ) -> Result<Self, JsValue> {
        let root = add_div(doc, parent, "partial-widget")?;

        let header = add_div(doc, &root, "env-header")?;
        add_heading(doc, &header, "h3", title)?;
        let header_controls = add_div(doc, &header, "env-header-controls")?;

        let store = Store::new(initial);
        let fallback_ratio = Rc::new(Cell::new(fallback_ratio));

        store.subscribe(move |partial| {
            on_change(*partial);
        });

        // 1. Variant Parameter Panels
        let (init_harm, init_series, init_fm, init_noise) =
            seed_variants(initial, fallback_ratio.get());

        let harmonic = {
            let store = store.clone();
            Rc::new(FieldGroup::mount(
                doc,
                &root,
                "partial-params",
                "tl-slider-label",
                init_harm,
                HARMONIC_DEFS,
                move |f| {
                    let env = store.get().env();
                    store.set(Partial::Harmonic {
                        ratio: f.ratio,
                        gain: f.gain,
                        env,
                    });
                },
            )?)
        };

        // HarmonicSeries panel: Family + Interval row -> Octave dropdown row -> Gain slider
        let series_panel = add_div(doc, &root, "partial-params")?;

        let series_gain_holder: Rc<RefCell<Option<Rc<SeriesGroup>>>> = Rc::new(RefCell::new(None));
        let octave_row_holder: Rc<RefCell<Option<Rc<OctaveRow>>>> = Rc::new(RefCell::new(None));

        let interval_cascade = {
            let store = store.clone();
            let series_gain_holder = Rc::clone(&series_gain_holder);
            let octave_row_holder = Rc::clone(&octave_row_holder);

            IntervalCascade::mount(doc, &series_panel, init_series.interval, move |interval| {
                if let Some(series_gain) = series_gain_holder.borrow().as_ref() {
                    let mut s = *series_gain.state.borrow();
                    s.interval = interval;
                    *series_gain.state.borrow_mut() = s;

                    if let Some(oct_row) = octave_row_holder.borrow().as_ref() {
                        oct_row.update(interval, s.octave);
                    }

                    let env = store.get().env();
                    store.set(Partial::HarmonicSeries {
                        interval,
                        octave: s.octave,
                        gain: s.gain,
                        env,
                    });
                }
            })?
        };

        let octave_row = {
            let store = store.clone();
            let series_gain_holder = Rc::clone(&series_gain_holder);
            let octave_row_holder_cb = Rc::clone(&octave_row_holder);

            let row = OctaveRow::mount(
                doc,
                &series_panel,
                init_series.interval,
                init_series.octave,
                move |octave| {
                    if let Some(series_gain) = series_gain_holder.borrow().as_ref() {
                        let mut s = *series_gain.state.borrow();
                        s.octave = octave;
                        *series_gain.state.borrow_mut() = s;

                        if let Some(oct_row) = octave_row_holder_cb.borrow().as_ref() {
                            oct_row.update(s.interval, octave);
                        }

                        let env = store.get().env();
                        store.set(Partial::HarmonicSeries {
                            interval: s.interval,
                            octave,
                            gain: s.gain,
                            env,
                        });
                    }
                },
            )?;
            *octave_row_holder.borrow_mut() = Some(Rc::clone(&row));
            row
        };

        let series_gain = {
            let store = store.clone();
            let group = Rc::new(FieldGroup::mount(
                doc,
                &series_panel,
                "partial-series-gain",
                "tl-slider-label",
                init_series,
                SERIES_GAIN_DEF,
                move |f| {
                    let env = store.get().env();
                    store.set(Partial::HarmonicSeries {
                        interval: f.interval,
                        octave: f.octave,
                        gain: f.gain,
                        env,
                    });
                },
            )?);
            *series_gain_holder.borrow_mut() = Some(Rc::clone(&group));
            group
        };

        let fm = {
            let store = store.clone();
            Rc::new(FieldGroup::mount(
                doc,
                &root,
                "partial-params",
                "tl-slider-label",
                init_fm,
                FM_DEFS,
                move |f| {
                    let env = store.get().env();
                    store.set(Partial::Fm {
                        ratio: f.ratio,
                        index: f.index,
                        env,
                    });
                },
            )?)
        };

        let noise = {
            let store = store.clone();
            Rc::new(FieldGroup::mount(
                doc,
                &root,
                "partial-params",
                "tl-slider-label",
                init_noise,
                NOISE_DEFS,
                move |f| {
                    let env = store.get().env();
                    store.set(Partial::Noise { gain: f.gain, env });
                },
            )?)
        };

        // 2. Partial Type Dropdown in Header
        let kind_select = {
            let doc_cb = doc.clone();
            let store = store.clone();
            let harmonic = Rc::clone(&harmonic);
            let series_panel = series_panel.clone();
            let interval_cascade = Rc::clone(&interval_cascade);
            let octave_row = Rc::clone(&octave_row);
            let series_gain = Rc::clone(&series_gain);
            let fm = Rc::clone(&fm);
            let noise = Rc::clone(&noise);
            let fallback_ratio = Rc::clone(&fallback_ratio);

            SelectRow::mount_items_with(
                doc,
                &header_controls,
                SelectSpec::new("Type"),
                &PartialKind::EDITABLE,
                |k| k.label(),
                initial.kind(),
                move |kind| {
                    let cur = store.get();
                    let env = cur.env();
                    let ratio = cur.effective_ratio(fallback_ratio.get());

                    let next = match kind {
                        PartialKind::Harmonic => {
                            let mut h = *harmonic.state.borrow();
                            h.ratio = ratio;
                            harmonic.set_value(h);
                            Partial::Harmonic {
                                ratio: h.ratio,
                                gain: h.gain,
                                env,
                            }
                        }
                        PartialKind::HarmonicSeries => {
                            let mut s = *series_gain.state.borrow();
                            let (interval, raw_octave) = HarmonicInterval::nearest(ratio);
                            let octave = raw_octave.min(5);
                            s.interval = interval;
                            s.octave = octave;
                            series_gain.set_value(s);
                            interval_cascade.set_interval(&doc_cb, interval);
                            octave_row.update(interval, octave);
                            Partial::HarmonicSeries {
                                interval,
                                octave,
                                gain: s.gain,
                                env,
                            }
                        }
                        PartialKind::Fm => {
                            let mut m = *fm.state.borrow();
                            m.ratio = ratio;
                            fm.set_value(m);
                            Partial::Fm {
                                ratio: m.ratio,
                                index: m.index,
                                env,
                            }
                        }
                        PartialKind::Noise => {
                            let n = *noise.state.borrow();
                            Partial::Noise { gain: n.gain, env }
                        }
                        PartialKind::Sample => cur,
                    };

                    sync_visibility(kind, &harmonic, &series_panel, &fm, &noise);
                    store.set(next);
                },
            )?
        };

        // 3. Embedded Envelope Widget (ADSR / AD / AR / DAHDSR)
        let envelope = {
            let store = store.clone();
            EnvelopeWidget::mount(
                doc,
                &root,
                gpu,
                "Envelope",
                initial.env(),
                move |new_env: EnvelopeParams| {
                    let mut next = store.get();
                    next.set_env(new_env);
                    store.set(next);
                },
            )?
        };

        sync_visibility(initial.kind(), &harmonic, &series_panel, &fm, &noise);

        Ok(Self {
            doc: doc.clone(),
            root,
            store,
            kind_select,
            harmonic,
            series_panel,
            interval_cascade,
            octave_row,
            series_gain,
            fm,
            noise,
            envelope,
            fallback_ratio,
        })
    }

    pub fn set_fallback_ratio(&self, ratio: f32) {
        self.fallback_ratio.set(ratio);
    }
}

impl Widget for PartialWidget {
    fn root(&self) -> &Element {
        &self.root
    }
}

impl ValueWidget<Partial> for PartialWidget {
    fn set_value(&self, partial: Partial) {
        let fallback = self.fallback_ratio.get();
        let (harm, ser, fm_vals, noise_vals) = seed_variants(partial, fallback);

        self.harmonic.set_value(harm);
        self.series_gain.set_value(ser);
        self.interval_cascade.set_interval(&self.doc, ser.interval);
        self.octave_row.update(ser.interval, ser.octave);
        self.fm.set_value(fm_vals);
        self.noise.set_value(noise_vals);
        self.envelope.set_value(partial.env());

        let idx = PartialKind::EDITABLE
            .iter()
            .position(|&k| k == partial.kind())
            .unwrap_or(0);
        self.kind_select.set_value(idx);

        sync_visibility(
            partial.kind(),
            &self.harmonic,
            &self.series_panel,
            &self.fm,
            &self.noise,
        );
        self.store.set(partial);
    }
}

fn sync_visibility(
    active: PartialKind,
    harmonic: &HarmonicGroup,
    series_panel: &Element,
    fm: &FmGroup,
    noise: &NoiseGroup,
) {
    harmonic.set_visible(active == PartialKind::Harmonic);
    if active == PartialKind::HarmonicSeries {
        let _ = series_panel.remove_attribute("hidden");
    } else {
        let _ = series_panel.set_attribute("hidden", "");
    }
    fm.set_visible(active == PartialKind::Fm);
    noise.set_visible(active == PartialKind::Noise);
}

fn seed_variants(
    partial: Partial,
    fallback_ratio: f32,
) -> (HarmonicFields, SeriesFields, FmFields, NoiseFields) {
    let ratio = partial.effective_ratio(fallback_ratio);
    let gain = partial.gain();
    let (nearest_iv, nearest_oct) = HarmonicInterval::nearest(ratio);

    let mut harm = HarmonicFields { ratio, gain };
    let mut series = SeriesFields {
        interval: nearest_iv,
        octave: nearest_oct.min(5),
        gain,
    };
    let mut fm = FmFields { ratio, index: 1.0 };
    let mut noise = NoiseFields { gain };

    match partial {
        Partial::Harmonic { ratio, gain, .. } => {
            harm = HarmonicFields { ratio, gain };
        }
        Partial::HarmonicSeries {
            interval,
            octave,
            gain,
            ..
        } => {
            series = SeriesFields {
                interval,
                octave: octave.min(5),
                gain,
            };
        }
        Partial::Fm { ratio, index, .. } => {
            fm = FmFields { ratio, index };
        }
        Partial::Noise { gain, .. } => {
            noise = NoiseFields { gain };
        }
        Partial::Sample { gain, .. } => {
            noise = NoiseFields { gain };
        }
    }

    (harm, series, fm, noise)
}
