//! UIA 事件唤醒 + 低频轮询兜底。

use super::*;
use std::sync::{Condvar, Mutex};
use std::time::Instant;

struct Wake {
    flag: Mutex<bool>,
    cv: Condvar,
}

impl Wake {
    fn new() -> std::sync::Arc<Self> {
        std::sync::Arc::new(Self {
            flag: Mutex::new(false),
            cv: Condvar::new(),
        })
    }

    fn notify(&self) {
        if let Ok(mut g) = self.flag.lock() {
            *g = true;
            self.cv.notify_all();
        }
    }

    fn wait_for(&self, timeout: Duration) {
        let Ok(guard) = self.flag.lock() else {
            std::thread::sleep(timeout);
            return;
        };
        let _ = self
            .cv
            .wait_timeout_while(guard, timeout, |armed| !*armed)
            .ok();
        if let Ok(mut g) = self.flag.lock() {
            *g = false;
        }
    }
}

struct NotifyStructure(std::sync::Arc<Wake>);
struct NotifyProperty(std::sync::Arc<Wake>);
struct NotifyFocus(std::sync::Arc<Wake>);

impl uiautomation::events::CustomStructureChangedEventHandler for NotifyStructure {
    fn handle(
        &self,
        _sender: &uiautomation::UIElement,
        _change_type: uiautomation::types::StructureChangeType,
        _runtime_id: Option<&[i32]>,
    ) -> uiautomation::Result<()> {
        self.0.notify();
        Ok(())
    }
}

impl uiautomation::events::CustomPropertyChangedEventHandler for NotifyProperty {
    fn handle(
        &self,
        _sender: &uiautomation::UIElement,
        _property: uiautomation::types::UIProperty,
        _new_value: uiautomation::variants::Variant,
    ) -> uiautomation::Result<()> {
        self.0.notify();
        Ok(())
    }
}

impl uiautomation::events::CustomFocusChangedEventHandler for NotifyFocus {
    fn handle(&self, _sender: &uiautomation::UIElement) -> uiautomation::Result<()> {
        self.0.notify();
        Ok(())
    }
}

struct EventGuard {
    automation: uiautomation::UIAutomation,
    root: Option<uiautomation::UIElement>,
    structure: Option<uiautomation::events::UIStructureChangeEventHandler>,
    property: Option<uiautomation::events::UIPropertyChangedEventHandler>,
    focus: Option<uiautomation::events::UIFocusChangedEventHandler>,
}

impl Drop for EventGuard {
    fn drop(&mut self) {
        if let (Some(root), Some(handler)) = (&self.root, &self.structure) {
            let _ = self
                .automation
                .remove_structure_changed_event_handler(root, handler);
        }
        if let (Some(root), Some(handler)) = (&self.root, &self.property) {
            let _ = self
                .automation
                .remove_property_changed_event_handler(root, handler);
        }
        if let Some(handler) = &self.focus {
            let _ = self.automation.remove_focus_changed_event_handler(handler);
        }
    }
}

fn subscribe(hwnd: Option<HWND>, wake: std::sync::Arc<Wake>) -> Option<EventGuard> {
    let automation = uiautomation::UIAutomation::new().ok()?;
    let root = if let Some(hwnd) = hwnd {
        let handle = uiautomation::types::Handle::from(hwnd.0 as isize);
        automation.element_from_handle(handle).ok()
    } else {
        automation.get_root_element().ok()
    }?;

    let structure =
        uiautomation::events::UIStructureChangeEventHandler::from(NotifyStructure(wake.clone()));
    let structure_ok = automation
        .add_structure_changed_event_handler(
            &root,
            uiautomation::types::TreeScope::Subtree,
            None,
            &structure,
        )
        .is_ok();

    let property =
        uiautomation::events::UIPropertyChangedEventHandler::from(NotifyProperty(wake.clone()));
    let property_ok = automation
        .add_property_changed_event_handler(
            &root,
            uiautomation::types::TreeScope::Subtree,
            None,
            &property,
            &[
                uiautomation::types::UIProperty::IsEnabled,
                uiautomation::types::UIProperty::BoundingRectangle,
                uiautomation::types::UIProperty::Name,
            ],
        )
        .is_ok();

    let focus = uiautomation::events::UIFocusChangedEventHandler::from(NotifyFocus(wake.clone()));
    let focus_ok = automation
        .add_focus_changed_event_handler(None, &focus)
        .is_ok();

    if !structure_ok && !property_ok && !focus_ok {
        return None;
    }
    Some(EventGuard {
        automation,
        root: Some(root),
        structure: structure_ok.then_some(structure),
        property: property_ok.then_some(property),
        focus: focus_ok.then_some(focus),
    })
}

/// 等到 `probe` 返回 `Some`，或超过 `timeout_ms`。
///
/// 能订上 UIA 事件时用事件唤醒，轮询间隔抬到至少 400ms；订不上就按 `poll_ms` 轮询。
pub(super) fn hybrid_wait<T>(
    timeout_ms: u64,
    poll_ms: u64,
    hwnd: Option<HWND>,
    mut probe: impl FnMut() -> Option<T>,
) -> Option<T> {
    let deadline = Instant::now() + Duration::from_millis(timeout_ms);
    let wake = Wake::new();
    let _guard = subscribe(hwnd, wake.clone());
    let fallback = if _guard.is_some() {
        poll_ms.max(400)
    } else {
        poll_ms.max(50)
    };
    loop {
        if let Some(v) = probe() {
            return Some(v);
        }
        let now = Instant::now();
        if now >= deadline {
            return None;
        }
        let remain = deadline.saturating_duration_since(now);
        let slice = remain.min(Duration::from_millis(fallback));
        wake.wait_for(slice);
    }
}
