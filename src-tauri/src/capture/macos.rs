//! Listen-only CGEventTap. A listen-only tap receives copies of events, so it
//! cannot delay or block input even if this thread stalls (REQ-020, REQ-023).

use std::{
    ffi::c_void,
    ptr::NonNull,
    thread,
    time::{Duration, Instant},
};

use objc2_core_foundation::{
    kCFRunLoopCommonModes, kCFRunLoopDefaultMode, CFMachPort, CFRetained, CFRunLoop,
    CFRunLoopRunResult,
};
use objc2_core_graphics::{
    CGEvent, CGEventField, CGEventTapLocation, CGEventTapOptions, CGEventTapPlacement,
    CGEventTapProxy, CGEventType, CGPreflightListenEventAccess, CGRequestListenEventAccess,
};

use super::{classify, Backend};
use crate::engine::KeyEvent;

struct Context {
    origin: Instant,
    on_key: Box<dyn Fn(KeyEvent)>,
}

pub(super) struct MacBackend {
    /// Boxed so its address stays fixed while a tap points at it.
    context: Box<Context>,
    tap: Option<CFRetained<CFMachPort>>,
}

impl MacBackend {
    /// Must be created on the thread that will call `pump`.
    pub(super) fn new(origin: Instant, on_key: Box<dyn Fn(KeyEvent)>) -> Self {
        Self {
            context: Box::new(Context { origin, on_key }),
            tap: None,
        }
    }

    fn create_tap(&self, mask: u64) -> Option<CFRetained<CFMachPort>> {
        let user_info: *const Context = &*self.context;
        // SAFETY: `callback` matches the expected signature, and `context`
        // outlives the tap: `Drop` invalidates the tap before freeing it, and
        // the callback runs only on this thread, inside `pump`.
        unsafe {
            CGEvent::tap_create(
                CGEventTapLocation::SessionEventTap,
                CGEventTapPlacement::TailAppendEventTap,
                CGEventTapOptions::ListenOnly,
                mask,
                Some(callback),
                user_info.cast_mut().cast::<c_void>(),
            )
        }
    }
}

impl Backend for MacBackend {
    fn has_access(&self) -> bool {
        CGPreflightListenEventAccess()
    }

    fn request_access(&self) {
        CGRequestListenEventAccess();
    }

    fn has_tap(&self) -> bool {
        self.tap.is_some()
    }

    fn open_tap(&mut self) -> bool {
        // macOS drops mask bits it does not allow instead of failing, so a tap
        // for modifiers alone could look healthy. Ask for key-downs by
        // themselves first.
        let Some(probe) = self.create_tap(1 << CGEventType::KeyDown.0) else {
            return false;
        };
        probe.invalidate();
        let mask = 1 << CGEventType::KeyDown.0 | 1 << CGEventType::FlagsChanged.0;
        let Some(tap) = self.create_tap(mask) else {
            return false;
        };
        let (Some(source), Some(run_loop)) = (
            CFMachPort::new_run_loop_source(None, Some(&tap), 0),
            CFRunLoop::current(),
        ) else {
            tap.invalidate();
            return false;
        };
        // SAFETY: reading an immutable CoreFoundation constant.
        run_loop.add_source(Some(&source), unsafe { kCFRunLoopCommonModes });
        CGEvent::tap_enable(&tap, true);
        self.tap = Some(tap);
        true
    }

    fn close_tap(&mut self) {
        if let Some(tap) = self.tap.take() {
            CGEvent::tap_enable(&tap, false);
            // Also removes its run loop source.
            tap.invalidate();
        }
    }

    fn tap_enabled(&self) -> bool {
        self.tap
            .as_deref()
            .is_some_and(|tap| tap.is_valid() && CGEvent::tap_is_enabled(tap))
    }

    fn enable_tap(&mut self) {
        if let Some(tap) = &self.tap {
            CGEvent::tap_enable(tap, true);
        }
    }

    fn pump(&mut self, limit: Duration) {
        if self.tap.is_none() {
            // A run loop without sources returns at once; do not spin.
            thread::sleep(limit);
            return;
        }
        // SAFETY: reading an immutable CoreFoundation constant.
        let mode = unsafe { kCFRunLoopDefaultMode };
        let result = CFRunLoop::run_in_mode(mode, limit.as_secs_f64(), false);
        if result == CFRunLoopRunResult::Finished {
            thread::sleep(limit);
        }
    }
}

impl Drop for MacBackend {
    fn drop(&mut self) {
        self.close_tap();
    }
}

/// Never modifies or drops the event, and must not panic.
unsafe extern "C-unwind" fn callback(
    _proxy: CGEventTapProxy,
    kind: CGEventType,
    event: NonNull<CGEvent>,
    user_info: *mut c_void,
) -> *mut CGEvent {
    if kind == CGEventType::TapDisabledByTimeout || kind == CGEventType::TapDisabledByUserInput {
        // Hand over to the supervisor, which checks permission first.
        if let Some(run_loop) = CFRunLoop::current() {
            run_loop.stop();
        }
        return event.as_ptr();
    }

    // SAFETY: the OS passes a valid event, and `user_info` is the `Context`
    // given to `tap_create`, alive as long as the tap.
    let (event_ref, context) = unsafe { (event.as_ref(), &*user_info.cast::<Context>()) };
    let field = |field| CGEvent::integer_value_field(Some(event_ref), field);
    let code = field(CGEventField::KeyboardEventKeycode);
    let flags = CGEvent::flags(Some(event_ref)).0;

    let press = if kind == CGEventType::KeyDown {
        let is_repeat = field(CGEventField::KeyboardEventAutorepeat) != 0;
        classify::key_down(code, flags, is_repeat)
    } else if kind == CGEventType::FlagsChanged {
        classify::flags_changed(code, flags)
    } else {
        None
    };
    if let Some(press) = press {
        (context.on_key)(KeyEvent {
            time: context.origin.elapsed(),
            is_character: press.is_character,
            is_repeat: press.is_repeat,
        });
    }
    event.as_ptr()
}
