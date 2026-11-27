use anyhow::Context as _;
use uuid::Uuid;
use x11rb::{
    connection::Connection as _,
    protocol::xproto::{self, ConnectionExt as _},
    xcb_ffi::XCBConnection,
};

use gpui::{Bounds, DisplayId, Pixels, PlatformDisplay, Size, point, px};

#[derive(Debug)]
pub(crate) struct X11Display {
    x_screen_index: usize,
    bounds: Bounds<Pixels>,
    /// The screen without the panels and docks (`_NET_WORKAREA`); the whole screen where the window manager
    /// publishes none.
    visible_bounds: Bounds<Pixels>,
    uuid: Uuid,
}

impl X11Display {
    pub(crate) fn new(
        xcb: &XCBConnection,
        scale_factor: f32,
        x_screen_index: usize,
    ) -> anyhow::Result<Self> {
        let screen = xcb
            .setup()
            .roots
            .get(x_screen_index)
            .with_context(|| format!("No screen found with index {x_screen_index}"))?;
        let bounds = Bounds {
            origin: Default::default(),
            size: Size {
                width: px(screen.width_in_pixels as f32 / scale_factor),
                height: px(screen.height_in_pixels as f32 / scale_factor),
            },
        };
        let visible_bounds = read_work_area(xcb, screen.root)
            .and_then(|area| clip_to_screen(area, screen.width_in_pixels, screen.height_in_pixels))
            .map_or(bounds, |(x, y, width, height)| Bounds {
                origin: point(px(x as f32 / scale_factor), px(y as f32 / scale_factor)),
                size: Size {
                    width: px(width as f32 / scale_factor),
                    height: px(height as f32 / scale_factor),
                },
            });
        Ok(Self {
            x_screen_index,
            bounds,
            visible_bounds,
            uuid: Uuid::from_bytes([0; 16]),
        })
    }
}

/// The root window's `_NET_WORKAREA` entry for the current desktop, in physical pixels (x, y, width, height). `None`
/// where the window manager publishes no such property or one that cannot be read.
fn read_work_area(xcb: &XCBConnection, root: xproto::Window) -> Option<(i32, i32, u32, u32)> {
    let work_area = xcb.intern_atom(true, b"_NET_WORKAREA").ok()?;
    let current_desktop = xcb.intern_atom(true, b"_NET_CURRENT_DESKTOP").ok()?;
    let work_area = work_area.reply().ok()?.atom;
    let current_desktop = current_desktop.reply().ok()?.atom;
    let values = cardinals(xcb, root, work_area)?;
    let desktop =
        cardinals(xcb, root, current_desktop).and_then(|desktop| desktop.first().copied());
    work_area_entry(&values, desktop)
}

/// The 32-bit values of a `CARDINAL` property of `window`; `None` where it is not set (or its atom is not interned).
fn cardinals(
    xcb: &XCBConnection,
    window: xproto::Window,
    property: xproto::Atom,
) -> Option<Vec<u32>> {
    if property == x11rb::NONE {
        return None;
    }
    let reply = xcb
        .get_property(false, window, property, xproto::AtomEnum::CARDINAL, 0, 4096)
        .ok()?
        .reply()
        .ok()?;
    Some(reply.value32()?.collect())
}

/// `_NET_WORKAREA` holds x, y, width and height for each desktop: the entry of `current_desktop`, else the first.
/// A list that is not whole entries is malformed.
fn work_area_entry(values: &[u32], current_desktop: Option<u32>) -> Option<(i32, i32, u32, u32)> {
    if values.is_empty() || !values.len().is_multiple_of(4) {
        return None;
    }
    let desktop = current_desktop
        .map(|desktop| desktop as usize)
        .filter(|desktop| (desktop + 1) * 4 <= values.len())
        .unwrap_or(0);
    let entry = &values[desktop * 4..desktop * 4 + 4];
    Some((entry[0] as i32, entry[1] as i32, entry[2], entry[3]))
}

/// The part of `area` on the screen; `None` where nothing of it is.
fn clip_to_screen(
    (x, y, width, height): (i32, i32, u32, u32),
    screen_width: u16,
    screen_height: u16,
) -> Option<(u32, u32, u32, u32)> {
    let left = i64::from(x).max(0);
    let top = i64::from(y).max(0);
    let right = (i64::from(x) + i64::from(width)).min(i64::from(screen_width));
    let bottom = (i64::from(y) + i64::from(height)).min(i64::from(screen_height));
    (right > left && bottom > top).then(|| {
        (
            left as u32,
            top as u32,
            (right - left) as u32,
            (bottom - top) as u32,
        )
    })
}

impl PlatformDisplay for X11Display {
    // An X screen spans every monitor, so it has no single refresh rate.
    fn refresh_interval(&self) -> Option<std::time::Duration> {
        None
    }

    fn id(&self) -> DisplayId {
        DisplayId::new(self.x_screen_index as u64)
    }

    fn uuid(&self) -> anyhow::Result<Uuid> {
        Ok(self.uuid)
    }

    fn bounds(&self) -> Bounds<Pixels> {
        self.bounds
    }

    fn visible_bounds(&self) -> Bounds<Pixels> {
        self.visible_bounds
    }
}
