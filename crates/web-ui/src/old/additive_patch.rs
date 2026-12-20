// use std::cell::RefCell;
// use std::collections::HashMap;
// use std::rc::Rc;

// use tl_audio::{AdditivePatch, AdsrParams, HarmonicInterval, PartialConfig};
// use tl_wgpu::WgpuDevice;
// use wasm_bindgen::JsValue;
// use web_sys::{Document, Element};

// use crate::{AdsrWidget, NumSlider, NumSliderSpec, SelectRow, add_button, add_div, add_heading, add_span};

// thread_local! {
//     static NEXT_HOOK_ID: RefCell<usize> = const { RefCell::new(1) };
//     static REFRESH_HOOKS: RefCell<HashMap<usize, Rc<dyn Fn()>>> = RefCell::new(HashMap::new());
// }

// fn alloc_hook_id() -> usize {
//     NEXT_HOOK_ID.with(|id| {
//         let mut guard = id.borrow_mut();
//         let current = *guard;
//         *guard += 1;
//         current
//     })
// }

// fn set_refresh_hook(id: usize, cb: Rc<dyn Fn()>) {
//     REFRESH_HOOKS.with(|hooks| {
//         hooks.borrow_mut().insert(id, cb);
//     });
// }

// fn trigger_refresh(id: usize) {
//     let cb = REFRESH_HOOKS.with(|hooks| hooks.borrow().get(&id).cloned());
//     if let Some(f) = cb {
//         f();
//     }
// }

// struct PatchBinder<const MAX_PARTIALS: usize, const MAX_FX: usize> {
//     state: Rc<RefCell<AdditivePatch<MAX_PARTIALS, MAX_FX>>>,
//     on_change: Rc<RefCell<dyn FnMut(AdditivePatch<MAX_PARTIALS, MAX_FX>)>>,
// }

// impl<const MAX_PARTIALS: usize, const MAX_FX: usize> Clone for PatchBinder<MAX_PARTIALS, MAX_FX> {
//     fn clone(&self) -> Self {
//         Self {
//             state: Rc::clone(&self.state),
//             on_change: Rc::clone(&self.on_change),
//         }
//     }
// }

// impl<const MAX_PARTIALS: usize, const MAX_FX: usize> PatchBinder<MAX_PARTIALS, MAX_FX> {
//     fn mutate(&self, f: impl FnOnce(&mut AdditivePatch<MAX_PARTIALS, MAX_FX>)) {
//         let updated = {
//             let mut p = self.state.borrow_mut();
//             f(&mut p);
//             *p
//         };
//         (self.on_change.borrow_mut())(updated);
//     }

//     fn slider(
//         &self,
//         doc: &Document,
//         parent: &Element,
//         label: &str,
//         range: (f32, f32, f32),
//         initial: f32,
//         unit: &str,
//         mut apply: impl FnMut(&mut PartialConfig, f32) + 'static,
//         sel_idx: usize,
//     ) -> Result<NumSlider, JsValue> {
//         let b = self.clone();
//         let (min, max, step) = range;
//         NumSlider::mount(
//             doc,
//             parent,
//             NumSliderSpec {
//                 label,
//                 label_class: "patch-param-label",
//                 min,
//                 max,
//                 step,
//                 initial,
//                 unit,
//             },
//             move |v| {
//                 b.mutate(|p| {
//                     if let Some(cfg) = &mut p.partials[sel_idx] {
//                         apply(cfg, v);
//                     }
//                 });
//             },
//         )
//     }
// }

// pub struct AdditivePatchWidget<const MAX_PARTIALS: usize, const MAX_FX: usize> {
//     pub state: Rc<RefCell<AdditivePatch<MAX_PARTIALS, MAX_FX>>>,
//     selected: Rc<RefCell<usize>>,
//     master_gain: NumSlider,
//     refresh_ui: Rc<dyn Fn()>,
// }

// impl<const MAX_PARTIALS: usize, const MAX_FX: usize> AdditivePatchWidget<MAX_PARTIALS, MAX_FX> {
//     pub fn mount(
//         doc: &Document,
//         parent: &Element,
//         gpu: &Rc<WgpuDevice>,
//         title: &str,
//         initial: AdditivePatch<MAX_PARTIALS, MAX_FX>,
//         on_change: impl FnMut(AdditivePatch<MAX_PARTIALS, MAX_FX>) + 'static,
//     ) -> Result<Self, JsValue> {
//         let root = add_div(doc, parent, "patch-widget")?;
//         add_heading(doc, &root, "h3", title)?;

//         let state = Rc::new(RefCell::new(initial));
//         let first_active = initial
//             .partials
//             .iter()
//             .position(|p| p.is_some())
//             .unwrap_or(0);
//         let selected = Rc::new(RefCell::new(first_active));
//         let binder = PatchBinder {
//             state: Rc::clone(&state),
//             on_change: Rc::new(RefCell::new(on_change)),
//         };

//         // 1. Master Gain
//         let master_wrap = add_div(doc, &root, "patch-master")?;
//         let master_gain = {
//             let b = binder.clone();
//             NumSlider::mount(
//                 doc,
//                 &master_wrap,
//                 NumSliderSpec {
//                     label: "Gain",
//                     label_class: "patch-param-label",
//                     min: 0.0,
//                     max: 2.0,
//                     step: 0.01,
//                     initial: initial.master_gain,
//                     unit: "",
//                 },
//                 move |v| b.mutate(|p| p.master_gain = v),
//             )?
//         };

//         // 2. Shared Partial ADSR Widget
//         let init_adsr = initial.partials[first_active]
//             .map(|cfg| cfg.adsr())
//             .unwrap_or_default();

//         let adsr_widget = Rc::new(AdsrWidget::mount(
//             doc,
//             &root,
//             gpu,
//             "Partial ADSR",
//             init_adsr,
//             {
//                 let b = binder.clone();
//                 let selected = Rc::clone(&selected);
//                 move |new_adsr| {
//                     let idx = *selected.borrow();
//                     b.mutate(|p| {
//                         if let Some(cfg) = &mut p.partials[idx] {
//                             cfg.set_adsr(new_adsr);
//                         }
//                     });
//                 }
//             },
//         )?);

//         // 3. Partials List & Active Partial Parameters
//         let slots_wrap = add_div(doc, &root, "patch-slots")?;
//         let params_wrap = add_div(doc, &root, "patch-params")?;
//         let hook_id = alloc_hook_id();

//         let refresh_ui: Rc<dyn Fn()> = {
//             let doc = doc.clone();
//             let slots_wrap = slots_wrap.clone();
//             let params_wrap = params_wrap.clone();
//             let binder = binder.clone();
//             let selected = Rc::clone(&selected);
//             let adsr_widget = Rc::clone(&adsr_widget);

//             Rc::new(move || {
//                 rebuild_editor(
//                     &doc,
//                     hook_id,
//                     &slots_wrap,
//                     &params_wrap,
//                     &binder,
//                     &selected,
//                     &adsr_widget,
//                 )
//                 .expect("failed to rebuild AdditivePatchWidget UI");
//             })
//         };

//         set_refresh_hook(hook_id, Rc::clone(&refresh_ui));
//         refresh_ui();

//         Ok(Self {
//             state,
//             selected,
//             master_gain,
//             refresh_ui,
//         })
//     }

//     /// Replaces the entire patch (e.g. when loading a preset bank entry)
//     pub fn set_patch(&self, patch: AdditivePatch<MAX_PARTIALS, MAX_FX>) {
//         *self.state.borrow_mut() = patch;
//         self.master_gain.set_value(patch.master_gain);

//         let first = patch
//             .partials
//             .iter()
//             .position(|p| p.is_some())
//             .unwrap_or(0);
//         *self.selected.borrow_mut() = first;
//         (self.refresh_ui)();
//     }
// }

// fn rebuild_editor<const MAX_PARTIALS: usize, const MAX_FX: usize>(
//     doc: &Document,
//     hook_id: usize,
//     slots_wrap: &Element,
//     params_wrap: &Element,
//     binder: &PatchBinder<MAX_PARTIALS, MAX_FX>,
//     selected: &Rc<RefCell<usize>>,
//     adsr_widget: &Rc<AdsrWidget>,
// ) -> Result<(), JsValue> {
//     slots_wrap.set_inner_html("");
//     params_wrap.set_inner_html("");

//     let patch = *binder.state.borrow();
//     let sel_idx = (*selected.borrow()).min(MAX_PARTIALS.saturating_sub(1));

//     // 1. Slot List
//     for i in 0..MAX_PARTIALS {
//         let cls = if i == sel_idx {
//             "patch-slot-row is-selected"
//         } else {
//             "patch-slot-row"
//         };
//         let row = add_div(doc, slots_wrap, cls)?;

//         let label = match patch.partials[i] {
//             Some(cfg) => format!("{}: {cfg}", i + 1),
//             None => format!("{}: — Empty —", i + 1),
//         };
//         let sel = Rc::clone(selected);
//         add_button(doc, &row, "patch-slot-btn", &label, move || {
//             *sel.borrow_mut() = i;
//             trigger_refresh(hook_id);
//         })?;

//         let b = binder.clone();
//         let sel = Rc::clone(selected);
//         let is_some = patch.partials[i].is_some();
//         add_button(
//             doc,
//             &row,
//             "patch-slot-act",
//             if is_some { "×" } else { "+" },
//             move || {
//                 b.mutate(|p| {
//                     p.partials[i] = (!is_some).then(|| PartialConfig::Harmonic {
//                         ratio: (i + 1) as f32,
//                         gain: 0.5 / ((i + 1) as f32),
//                         adsr: AdsrParams::default(),
//                     });
//                 });
//                 if !is_some {
//                     *sel.borrow_mut() = i;
//                 }
//                 trigger_refresh(hook_id);
//             },
//         )?;
//     }

//     // 2. Active Partial Editor
//     let Some(active_cfg) = patch.partials[sel_idx] else {
//         add_span(
//             doc,
//             params_wrap,
//             "patch-empty-msg",
//             "Click + on a slot to add a partial.",
//         )?;
//         adsr_widget.set_params(AdsrParams::default());
//         return Ok(());
//     };
//     adsr_widget.set_params(active_cfg.adsr());

//     let mut types = vec!["Harmonic", "Harmonic Series", "FM Mod", "Noise"];
//     if matches!(active_cfg, PartialConfig::Sample { .. }) {
//         types.push("Sample (ROM)");
//     }
//     let type_idx = match active_cfg {
//         PartialConfig::Harmonic { .. } => 0,
//         PartialConfig::HarmonicSeries { .. } => 1,
//         PartialConfig::Fm { .. } => 2,
//         PartialConfig::Noise { .. } => 3,
//         PartialConfig::Sample { .. } => 4,
//     };

//     let b = binder.clone();
//     SelectRow::mount(
//         doc,
//         params_wrap,
//         "Type",
//         "patch-param-label",
//         &types,
//         type_idx,
//         move |idx| {
//             b.mutate(|p| {
//                 if let Some(cur) = p.partials[sel_idx] {
//                     p.partials[sel_idx] = Some(cur.into_kind(idx, (sel_idx + 1) as f32));
//                 }
//             });
//             trigger_refresh(hook_id);
//         },
//     )?;

//     match active_cfg {
//         PartialConfig::Harmonic { ratio, gain, .. } => {
//             binder.slider(
//                 doc,
//                 params_wrap,
//                 "Ratio",
//                 (0.25, 32.0, 0.01),
//                 ratio,
//                 "×",

//                 |c, v| {
//                     if let PartialConfig::Harmonic { ratio, .. } = c {
//                         *ratio = v;
//                     }
//                 },
//                 sel_idx,
//             )?;
//             binder.slider(
//                 doc,
//                 params_wrap,
//                 "Gain",
//                 (0.0, 1.0, 0.01),
//                 gain,
//                 "",

//                 |c, v| {
//                     if let PartialConfig::Harmonic { gain, .. } = c {
//                         *gain = v;
//                     }
//                 },
//                 sel_idx,
//             )?;
//         }
//         PartialConfig::HarmonicSeries { interval, gain, .. } => {
//             let b = binder.clone();
//             SelectRow::mount_items(
//                 doc,
//                 params_wrap,
//                 "Interval",
//                 "patch-param-label",
//                 HarmonicInterval::ALL,
//                 interval,
//                 move |iv| {
//                     b.mutate(|p| {
//                         if let Some(PartialConfig::HarmonicSeries { interval, .. }) =
//                             &mut p.partials[sel_idx]
//                         {
//                             *interval = iv;
//                         }
//                     });
//                     trigger_refresh(hook_id);
//                 },
//             )?;
//             binder.slider(
//                 doc,
//                 params_wrap,
//                 "Gain",
//                 (0.0, 1.0, 0.01),
//                 gain,
//                 "",

//                 |c, v| {
//                     if let PartialConfig::HarmonicSeries { gain, .. } = c {
//                         *gain = v;
//                     }
//                 },
//                 sel_idx,
//             )?;
//         }
//         PartialConfig::Fm { ratio, index, .. } => {
//             binder.slider(
//                 doc,
//                 params_wrap,
//                 "Ratio",
//                 (0.25, 32.0, 0.01),
//                 ratio,
//                 "×",

//                 |c, v| {
//                     if let PartialConfig::Fm { ratio, .. } = c {
//                         *ratio = v;
//                     }
//                 },
//                 sel_idx,
//             )?;
//             binder.slider(
//                 doc,
//                 params_wrap,
//                 "Index",
//                 (0.0, 10.0, 0.01),
//                 index,
//                 "",

//                 |c, v| {
//                     if let PartialConfig::Fm { index, .. } = c {
//                         *index = v;
//                     }
//                 },
//                 sel_idx,
//             )?;
//         }
//         PartialConfig::Noise { gain, .. } => {
//             binder.slider(
//                 doc,
//                 params_wrap,
//                 "Gain",
//                 (0.0, 1.0, 0.01),
//                 gain,
//                 "",

//                 |c, v| {
//                     if let PartialConfig::Noise { gain, .. } = c {
//                         *gain = v;
//                     }
//                 },
//                 sel_idx,
//             )?;
//         }
//         PartialConfig::Sample {
//             root_freq_hz,
//             gain,
//             ..
//         } => {
//             binder.slider(
//                 doc,
//                 params_wrap,
//                 "Root",
//                 (0.0, 2000.0, 1.0),
//                 root_freq_hz,
//                 "Hz",

//                 |c, v| {
//                     if let PartialConfig::Sample { root_freq_hz, .. } = c {
//                         *root_freq_hz = v;
//                     }
//                 },
//                 sel_idx,
//             )?;
//             binder.slider(
//                 doc,
//                 params_wrap,
//                 "Gain",
//                 (0.0, 1.0, 0.01),
//                 gain,
//                 "",

//                 |c, v| {
//                     if let PartialConfig::Sample { gain, .. } = c {
//                         *gain = v;
//                     }
//                 },
//                 sel_idx,
//             )?;
//         }
//     }

//     Ok(())
// }
