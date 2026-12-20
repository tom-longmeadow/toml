use std::cell::RefCell;
use std::rc::Rc;

use wasm_bindgen::JsValue;
use web_sys::{Document, Element};

use crate::{NumSlider, NumSliderSpec, SelectRow, SelectSpec, ValueWidget, Widget, add_div};

/// Defines how a single field on struct `T` maps to a UI control.
pub enum FieldKind<T> {
    Slider {
        min: f32,
        max: f32,
        step: f32,
        unit: &'static str,
        get: fn(&T) -> f32,
        set: fn(&mut T, f32),
    },
    Select {
        options: &'static [&'static str],
        get: fn(&T) -> usize,
        set: fn(&mut T, usize),
    },
}

/// Declarative descriptor for a single field on parameter struct `T`.
pub struct FieldDef<T> {
    pub label: &'static str,
    pub kind: FieldKind<T>,
}

impl<T> FieldDef<T> {
    /// Shorthand constructor for a `0.0..max` slider with `0.01` step.
    pub const fn slider(
        label: &'static str,
        max: f32,
        unit: &'static str,
        get: fn(&T) -> f32,
        set: fn(&mut T, f32),
    ) -> Self {
        Self {
            label,
            kind: FieldKind::Slider {
                min: 0.0,
                max,
                step: 0.01,
                unit,
                get,
                set,
            },
        }
    }

    /// Full-control slider constructor when custom `min` or `step` is needed.
    pub const fn slider_range(
        label: &'static str,
        min: f32,
        max: f32,
        step: f32,
        unit: &'static str,
        get: fn(&T) -> f32,
        set: fn(&mut T, f32),
    ) -> Self {
        Self {
            label,
            kind: FieldKind::Slider {
                min,
                max,
                step,
                unit,
                get,
                set,
            },
        }
    }

    /// Constructor for a dropdown select field backed by a `usize` index.
    pub const fn select(
        label: &'static str,
        options: &'static [&'static str],
        get: fn(&T) -> usize,
        set: fn(&mut T, usize),
    ) -> Self {
        Self {
            label,
            kind: FieldKind::Select { options, get, set },
        }
    }
}

pub struct FieldGroup<T, const N: usize> {
    root: Element,
    pub state: Rc<RefCell<T>>,
    sync_fns: [Box<dyn Fn(&T)>; N],
    max_fns: [Box<dyn Fn(f32)>; N],
}

impl<T: Copy + 'static, const N: usize> FieldGroup<T, N> {
    pub fn mount(
        doc: &Document,
        parent: &Element,
        group_class: &str,
        label_class: &str,
        initial: T,
        defs: [FieldDef<T>; N],
        on_change: impl FnMut(T) + 'static,
    ) -> Result<Self, JsValue> {
        let root = add_div(doc, parent, group_class)?;
        let state = Rc::new(RefCell::new(initial));
        let on_change: Rc<RefCell<dyn FnMut(T)>> = Rc::new(RefCell::new(on_change));

        let mut syncs: Vec<Box<dyn Fn(&T)>> = Vec::with_capacity(N);
        let mut maxes: Vec<Box<dyn Fn(f32)>> = Vec::with_capacity(N);

        for def in defs {
            match def.kind {
                FieldKind::Slider {
                    min,
                    max,
                    step,
                    unit,
                    get,
                    set,
                } => {
                    let spec = NumSliderSpec {
                        label: def.label,
                        label_class,
                        min,
                        max,
                        step,
                        initial: get(&initial),
                        unit,
                        editable_num: true,
                        precision: 2,
                    };
                    let slider = Rc::new(NumSlider::mount_field(
                        doc, &root, spec, &state, &on_change, set,
                    )?);

                    let slider_sync = Rc::clone(&slider);
                    syncs.push(Box::new(move |params: &T| {
                        slider_sync.set_value(get(params));
                    }));

                    let slider_max = Rc::clone(&slider);
                    maxes.push(Box::new(move |new_max: f32| {
                        slider_max.set_max(new_max);
                    }));
                }
                FieldKind::Select { options, get, set } => {
                    let mut spec = SelectSpec::new(def.label);
                    spec.label_class = label_class;
                    let select = SelectRow::mount_field(
                        doc,
                        &root,
                        spec,
                        options,
                        get(&initial),
                        &state,
                        &on_change,
                        set,
                    )?;
                    syncs.push(Box::new(move |params: &T| {
                        select.set_value(get(params));
                    }));
                    maxes.push(Box::new(|_| {}));
                }
            }
        }

        let sync_fns: [Box<dyn Fn(&T)>; N] = syncs
            .try_into()
            .unwrap_or_else(|_| unreachable!());
        let max_fns: [Box<dyn Fn(f32)>; N] = maxes
            .try_into()
            .unwrap_or_else(|_| unreachable!());

        Ok(Self {
            root,
            state,
            sync_fns,
            max_fns,
        })
    }

    /// Updates the maximum value of the slider at `idx` (no-op for non-slider fields).
    pub fn set_field_max(&self, idx: usize, max: f32) {
        if let Some(f) = self.max_fns.get(idx) {
            f(max);
        }
    }
}

impl<T, const N: usize> Widget for FieldGroup<T, N> {
    fn root(&self) -> &Element {
        &self.root
    }
}

impl<T: Copy + 'static, const N: usize> ValueWidget<T> for FieldGroup<T, N> {
    fn set_value(&self, params: T) {
        *self.state.borrow_mut() = params;
        for sync in &self.sync_fns {
            sync(&params);
        }
    }
}
