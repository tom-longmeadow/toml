use std::cell::RefCell;
use std::rc::Rc;

type Listener<T> = Box<dyn FnMut(&T)>;

/// Lightweight reactive state container for single-threaded WASM UIs.
pub struct Store<T> {
    value: Rc<RefCell<T>>,
    listeners: Rc<RefCell<Vec<Listener<T>>>>,
}

impl<T: Copy + 'static> Store<T> {
    pub fn new(initial: T) -> Self {
        Self {
            value: Rc::new(RefCell::new(initial)),
            listeners: Rc::new(RefCell::new(Vec::new())),
        }
    }

    pub fn get(&self) -> T {
        *self.value.borrow()
    }

    /// Replaces the current value and notifies all subscribers.
    pub fn set(&self, next: T) {
        *self.value.borrow_mut() = next;
        self.notify(&next);
    }

    /// Mutates the current value in place and notifies all subscribers.
    pub fn update(&self, f: impl FnOnce(&mut T)) {
        let next = {
            let mut val = self.value.borrow_mut();
            f(&mut val);
            *val
        };
        self.notify(&next);
    }

    /// Registers a listener and immediately invokes it once with the current value.
    pub fn subscribe(&self, mut f: impl FnMut(&T) + 'static) {
        {
            let current = self.value.borrow();
            f(&current);
        }
        self.listeners.borrow_mut().push(Box::new(f));
    }

    /// Binds a `ValueWidget<T>` directly so external `store.set()` / `store.update()` calls
    /// automatically sync the UI control.
    pub fn bind_widget<W: crate::ValueWidget<T> + 'static>(&self, widget: Rc<W>) {
        self.subscribe(move |val| widget.set_value(*val));
    }

    fn notify(&self, val: &T) {
        // Temporarily take the listener vec so a listener can safely call `store.get()`
        // or `store.subscribe()` without causing a `RefCell` double-borrow panic.
        let mut cbs = std::mem::take(&mut *self.listeners.borrow_mut());
        for cb in &mut cbs {
            cb(val);
        }
        let mut current = self.listeners.borrow_mut();
        cbs.append(&mut *current);
        *current = cbs;
    }
}

impl<T> Clone for Store<T> {
    fn clone(&self) -> Self {
        Self {
            value: Rc::clone(&self.value),
            listeners: Rc::clone(&self.listeners),
        }
    }
}
