use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::{closure::Closure, JsCast};

/// Keeps a stack of mutually exclusive panels sized to its visible content.
#[component]
pub(super) fn MeasuredPanels(animated: bool, children: Children) -> impl IntoView {
    let inner = NodeRef::<Div>::new();
    let height = RwSignal::new(None::<f64>);
    if animated {
        Effect::new(move |_| {
            let Some(element) = inner.get() else { return };
            let measure = move || {
                if let Some(inner) = inner.try_get_untracked().flatten() {
                    let size = inner.get_bounding_client_rect().height();
                    height.set(Some(size));
                }
            };
            measure();
            let callback = Closure::<dyn Fn()>::new(measure);
            if let Ok(observer) = web_sys::ResizeObserver::new(callback.as_ref().unchecked_ref()) {
                observer.observe(&element);
                let observer = StoredValue::new_local((observer, callback));
                on_cleanup(move || { let _ = observer.try_with_value(|(observer, _)| observer.disconnect()); });
            }
        });
    }

    view! {
        <div class="min-w-0 flex-1 overflow-clip motion-safe:transition-[height] motion-safe:duration-400 motion-safe:ease-[cubic-bezier(.25,.8,.25,1)]"
            data-slot="measured-panels"
            style:height=move || height.get().map(|size| format!("{size}px"))>
            <div class="flow-root min-w-0" node_ref=inner>{children()}</div>
        </div>
    }
}
