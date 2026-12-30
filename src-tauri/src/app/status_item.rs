//! Draws the menu bar item. Tauri's title is one plain string, but the design
//! needs steady digits, a smaller unit and a fixed width, so the AppKit button
//! is styled directly.

use objc2::{rc::Retained, runtime::AnyObject};
use objc2_app_kit::{
    NSAttributedStringNSStringDrawing, NSAutoresizingMaskOptions, NSColor, NSFont,
    NSFontAttributeName, NSFontWeightMedium, NSFontWeightSemibold, NSForegroundColorAttributeName,
    NSStatusItem, NSVariableStatusItemLength,
};
use objc2_foundation::{
    MainThreadMarker, NSAttributedString, NSDictionary, NSMutableAttributedString, NSString,
};
use tauri::{image::Image, tray::TrayIcon, Runtime};

use super::title::{Tint, Title};

/// Space around a live value inside its fixed-width item.
const PADDING: f64 = 10.0;

pub fn draw<R: Runtime>(
    tray: &TrayIcon<R>,
    symbol: Image<'static>,
    title: Title,
) -> tauri::Result<()> {
    tray.set_tooltip(Some(title.tooltip))?;
    // The image goes through Tauri so it stays a template image.
    tray.set_icon_templated(title.symbol.then_some(symbol))?;
    tray.with_inner_tray_icon(move |inner| {
        let (Some(item), Some(mtm)) = (inner.ns_status_item(), MainThreadMarker::new()) else {
            return;
        };
        apply(&item, &title, mtm);
    })
}

fn apply(item: &NSStatusItem, title: &Title, mtm: MainThreadMarker) {
    let Some(button) = item.button(mtm) else {
        return;
    };
    let text = attributed(&title.value, &title.unit, title.tint);
    button.setAttributedTitle(&text);
    item.setLength(match title.widest {
        // A value longer than the reserved one still gets its full width.
        Some(widest) => {
            let reserved = attributed(widest, &title.unit, title.tint).size().width;
            reserved.max(text.size().width) + PADDING
        }
        None => NSVariableStatusItemLength,
    });
    // The tray library puts a click-catching view over the button and only
    // resizes it from its own setters; make it follow the button instead.
    for view in button.subviews() {
        view.setFrame(button.bounds());
        view.setAutoresizingMask(
            NSAutoresizingMaskOptions::ViewWidthSizable
                | NSAutoresizingMaskOptions::ViewHeightSizable,
        );
    }
}

/// `value` in the menu bar font with equal-width digits, then a slightly
/// smaller `unit`.
fn attributed(value: &str, unit: &str, tint: Tint) -> Retained<NSAttributedString> {
    // SAFETY: reading immutable AppKit constants.
    let (medium, semibold) = unsafe { (NSFontWeightMedium, NSFontWeightSemibold) };
    let color = match tint {
        Tint::Normal => NSColor::labelColor(),
        Tint::Warning => NSColor::systemOrangeColor(),
    };
    let text = NSMutableAttributedString::new();
    text.appendAttributedString(&run(
        value,
        &NSFont::monospacedDigitSystemFontOfSize_weight(13.0, medium),
        &color,
    ));
    if !unit.is_empty() {
        text.appendAttributedString(&run(
            &format!(" {unit}"),
            &NSFont::systemFontOfSize_weight(11.5, semibold),
            &color,
        ));
    }
    Retained::into_super(text)
}

fn run(text: &str, font: &NSFont, color: &NSColor) -> Retained<NSAttributedString> {
    // SAFETY: reading immutable AppKit constants.
    let keys = unsafe { [NSFontAttributeName, NSForegroundColorAttributeName] };
    let values: [&AnyObject; 2] = [font, color];
    let attributes = NSDictionary::from_slices(&keys, &values);
    // SAFETY: each attribute key is paired with a value of its documented type.
    unsafe {
        NSAttributedString::initWithString_attributes(
            objc2::AllocAnyThread::alloc(),
            &NSString::from_str(text),
            Some(&attributes),
        )
    }
}
