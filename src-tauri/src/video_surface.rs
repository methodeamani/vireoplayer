use std::cell::RefCell;
use std::sync::mpsc;
use std::sync::Mutex;
use std::time::Duration;

use gtk::prelude::*;
use tauri::AppHandle;

use crate::error::{AppError, AppResult};

thread_local! {
    static SURFACE: RefCell<Option<gtk::DrawingArea>> = const { RefCell::new(None) };
}

static SURFACE_XID: Mutex<Option<u32>> = Mutex::new(None);

pub fn install(webview: &webkit2gtk::WebView) {
    let Some(parent) = webview.parent() else {
        return;
    };
    let Ok(container) = parent.downcast::<gtk::Box>() else {
        return;
    };
    let position = container.child_position(webview);

    let overlay = gtk::Overlay::new();
    container.remove(webview);
    overlay.add(webview);

    let area = gtk::DrawingArea::new();
    area.set_halign(gtk::Align::Start);
    area.set_valign(gtk::Align::Start);
    area.set_margin_start(0);
    area.set_margin_top(0);
    area.set_size_request(0, 0);
    area.connect_realize(|area| {
        if let Some(window) = area.window() {
            if let Ok(x11) = window.downcast::<gdkx11::X11Window>() {
                if let Ok(mut slot) = SURFACE_XID.lock() {
                    *slot = Some(x11.xid() as u32);
                }
            }
        }
    });

    overlay.add_overlay(&area);
    overlay.set_overlay_pass_through(&area, true);
    container.pack_start(&overlay, true, true, 0);
    if position >= 0 {
        container.reorder_child(&overlay, position);
    }
    overlay.show_all();

    SURFACE.with(|slot| {
        *slot.borrow_mut() = Some(area);
    });
}

pub fn attach(app: &AppHandle) -> AppResult<Option<u32>> {
    let (sender, receiver) = mpsc::channel();
    app.run_on_main_thread(move || {
        let xid = SURFACE.with(|slot| {
            let borrowed = slot.borrow();
            let Some(area) = borrowed.as_ref() else {
                return None;
            };
            if area.window().is_none() {
                area.show();
                area.realize();
            }
            area.window()
                .and_then(|window| window.downcast::<gdkx11::X11Window>().ok())
                .map(|window| window.xid() as u32)
        });
        let _ = sender.send(xid);
    })
    .map_err(|error| AppError::Engine(format!("surface vidéo : {error}")))?;

    receiver
        .recv_timeout(Duration::from_secs(2))
        .map_err(|_| AppError::Engine("surface vidéo : délai dépassé".to_string()))
}

pub fn set_geometry(x: f64, y: f64, width: f64, height: f64, visible: bool) {
    SURFACE.with(|slot| {
        let borrowed = slot.borrow();
        let Some(area) = borrowed.as_ref() else {
            return;
        };
        let width = width.max(0.0).round() as i32;
        let height = height.max(0.0).round() as i32;
        if visible && width > 0 && height > 0 {
            area.set_margin_start(x.max(0.0).round() as i32);
            area.set_margin_top(y.max(0.0).round() as i32);
            area.set_size_request(width, height);
            area.show();
        } else {
            area.hide();
        }
    });
}
