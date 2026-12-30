//! The floating mini window (REQ-040..044). The page is built by Tauri, then
//! its view is moved into an AppKit panel of our own: a borderless,
//! non-activating panel never takes keyboard focus and may float over
//! full-screen apps. Tauri's own window stays hidden. Main thread only.

use std::cell::RefCell;

use objc2::{
    define_class, msg_send, rc::Retained, runtime::ProtocolObject, sel, DefinedClass,
    MainThreadOnly,
};
use objc2_app_kit::{
    NSApplication, NSApplicationDidBecomeActiveNotification,
    NSApplicationDidChangeScreenParametersNotification, NSBackingStoreType, NSColor,
    NSFloatingWindowLevel, NSNormalWindowLevel, NSPanel, NSScreen, NSWindow,
    NSWindowCollectionBehavior, NSWindowDelegate, NSWindowStyleMask,
};
use objc2_foundation::{
    MainThreadMarker, NSNotification, NSNotificationCenter, NSObject, NSObjectProtocol, NSPoint,
    NSRect, NSSize, NSString,
};
use objc2_quartz_core::kCACornerCurveContinuous;
use tauri::{AppHandle, WebviewUrl, WebviewWindowBuilder};

use super::{
    controller,
    placement::{self, Rect},
};

pub const LABEL: &str = "mini";
const WIDTH: f64 = 168.0;
const HEIGHT: f64 = 104.0;
const RADIUS: f64 = 12.0;
/// Wait for a drag to settle before writing the position to disk.
const SAVE_DELAY: f64 = 0.5;

struct Mini {
    panel: Retained<NSPanel>,
    // The panel holds its delegate weakly.
    _delegate: Retained<Delegate>,
}

thread_local! {
    static MINI: RefCell<Option<Mini>> = const { RefCell::new(None) };
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "KinetikMiniDelegate"]
    #[ivars = AppHandle]
    struct Delegate;

    unsafe impl NSObjectProtocol for Delegate {}

    unsafe impl NSWindowDelegate for Delegate {
        #[unsafe(method(windowDidMove:))]
        fn window_did_move(&self, _notification: &NSNotification) {
            // SAFETY: both selectors take no meaningful argument and exist below.
            unsafe {
                let _: () = msg_send![
                    objc2::class!(NSObject),
                    cancelPreviousPerformRequestsWithTarget: self
                ];
                let _: () = msg_send![
                    self,
                    performSelector: sel!(savePosition),
                    withObject: None::<&NSObject>,
                    afterDelay: SAVE_DELAY
                ];
            }
        }
    }

    impl Delegate {
        #[unsafe(method(savePosition))]
        fn save_position(&self) {
            if let Some(origin) = origin() {
                controller::moved(self.ivars(), origin);
            }
        }

        /// Selected with Cmd+Tab or the Dock: a normal window comes forward.
        #[unsafe(method(appActivated:))]
        fn app_activated(&self, _notification: &NSNotification) {
            controller::activated(self.ivars());
        }

        #[unsafe(method(screensChanged:))]
        fn screens_changed(&self, _notification: &NSNotification) {
            if let Some(panel) = panel() {
                let at = panel.frame().origin;
                put(&panel, Some((at.x, at.y)));
            }
        }
    }
);

/// Builds the hidden panel; `show` makes it appear.
pub fn create(app: &AppHandle, saved: Option<(f64, f64)>) -> tauri::Result<()> {
    let Some(mtm) = MainThreadMarker::new() else {
        return Ok(());
    };
    let source = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App("mini.html".into()))
        .title("Kinetik")
        .inner_size(WIDTH, HEIGHT)
        .decorations(false)
        .transparent(true)
        .visible(false)
        .focused(false)
        // A click on a button must work while another app is in front.
        .accept_first_mouse(true)
        .build()?;
    // SAFETY: Tauri returns its live NSWindow, and we are on the main thread.
    let source = unsafe { &*source.ns_window()?.cast::<NSWindow>() };

    let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(WIDTH, HEIGHT));
    // Non-activating has to be set here: changing it later is unreliable.
    let mask = NSWindowStyleMask::Borderless
        | NSWindowStyleMask::NonactivatingPanel
        | NSWindowStyleMask::Miniaturizable;
    let panel = NSPanel::initWithContentRect_styleMask_backing_defer(
        NSPanel::alloc(mtm),
        frame,
        mask,
        NSBackingStoreType::Buffered,
        false,
    );
    // SAFETY: we keep the only owning reference, so AppKit must not free it.
    unsafe { panel.setReleasedWhenClosed(false) };
    panel.setTitle(&NSString::from_str("Kinetik"));
    panel.setOpaque(false);
    panel.setBackgroundColor(Some(&NSColor::clearColor()));
    panel.setHasShadow(true);
    panel.setHidesOnDeactivate(false);
    panel.setContentView(source.contentView().as_deref());
    // Rounded by the system, so the corners, edge and shadow agree.
    if let Some(view) = panel.contentView() {
        view.setWantsLayer(true);
        if let Some(layer) = view.layer() {
            layer.setCornerRadius(RADIUS);
            // SAFETY: reading an immutable Core Animation constant.
            layer.setCornerCurve(unsafe { kCACornerCurveContinuous });
            layer.setMasksToBounds(true);
        }
    }

    let delegate = Delegate::alloc(mtm).set_ivars(app.clone());
    // SAFETY: NSObject's designated initializer.
    let delegate: Retained<Delegate> = unsafe { msg_send![super(delegate), init] };
    panel.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
    let center = NSNotificationCenter::defaultCenter();
    // SAFETY: the observer lives as long as the app and implements the selectors.
    unsafe {
        center.addObserver_selector_name_object(
            &delegate,
            sel!(appActivated:),
            Some(NSApplicationDidBecomeActiveNotification),
            None,
        );
        center.addObserver_selector_name_object(
            &delegate,
            sel!(screensChanged:),
            Some(NSApplicationDidChangeScreenParametersNotification),
            None,
        );
    }

    put(&panel, saved);
    MINI.set(Some(Mini {
        panel,
        _delegate: delegate,
    }));
    Ok(())
}

/// Shows the window, or brings it back from the Dock, without focusing it.
pub fn show() {
    if let Some(panel) = panel() {
        if panel.isMiniaturized() {
            panel.deminiaturize(None);
        }
        let at = panel.frame().origin;
        put(&panel, Some((at.x, at.y)));
        panel.orderFrontRegardless();
    }
}

/// A click does not activate us, so an unpinned window must be raised by hand.
pub fn raise() {
    if let Some(panel) = panel() {
        panel.orderFrontRegardless();
    }
}

pub fn hide() {
    if let Some(panel) = panel() {
        panel.orderOut(None);
    }
}

pub fn minimize() {
    if let Some(panel) = panel() {
        panel.miniaturize(None);
    }
}

pub fn is_minimized() -> bool {
    panel().is_some_and(|panel| panel.isMiniaturized())
}

/// Pinned floats above other windows, on every Space and over full-screen apps.
pub fn set_pinned(pinned: bool) {
    if let Some(panel) = panel() {
        panel.setFloatingPanel(pinned);
        panel.setLevel(if pinned {
            NSFloatingWindowLevel
        } else {
            NSNormalWindowLevel
        });
        panel.setCollectionBehavior(if pinned {
            NSWindowCollectionBehavior::CanJoinAllSpaces
                | NSWindowCollectionBehavior::FullScreenAuxiliary
        } else {
            // A normal window, also in Mission Control.
            NSWindowCollectionBehavior::Managed | NSWindowCollectionBehavior::ParticipatesInCycle
        });
    }
}

/// Follows the mouse until it is released; call while the button is down.
pub fn drag() {
    let (Some(panel), Some(mtm)) = (panel(), MainThreadMarker::new()) else {
        return;
    };
    if let Some(event) = NSApplication::sharedApplication(mtm).currentEvent() {
        panel.orderFrontRegardless();
        panel.performWindowDragWithEvent(&event);
    }
}

/// The shadow follows what the page draws, so recompute it once it has drawn.
pub fn refresh_shadow() {
    if let Some(panel) = panel() {
        panel.invalidateShadow();
    }
}

fn panel() -> Option<Retained<NSPanel>> {
    // Returned by clone so no borrow is held while AppKit calls back into us.
    MINI.with_borrow(|mini| mini.as_ref().map(|mini| mini.panel.clone()))
}

fn origin() -> Option<(f64, f64)> {
    panel()
        .filter(|panel| !panel.isMiniaturized())
        .map(|panel| (panel.frame().origin.x, panel.frame().origin.y))
}

fn put(panel: &NSPanel, wanted: Option<(f64, f64)>) {
    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    // The first screen is the one with the menu bar.
    let screens: Vec<Rect> = NSScreen::screens(mtm)
        .iter()
        .map(|screen| {
            let area = screen.visibleFrame();
            Rect {
                x: area.origin.x,
                y: area.origin.y,
                width: area.size.width,
                height: area.size.height,
            }
        })
        .collect();
    if let Some((x, y)) = placement::place(wanted, (WIDTH, HEIGHT), &screens) {
        panel.setFrameOrigin(NSPoint::new(x, y));
    }
}
