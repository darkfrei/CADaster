// CADaster, step 2: a sketch on the XY plane drawn with the mouse, sizes, extrude, STEP.
// this file is only the window: it hands the mouse and the keys to app.rs and paints the
// canvas it gets back, with the video card (gpu.rs) or, when there is none, the processor.
//   cadaster --run "rect 0 0 60 40; circle 30 20 8; extrude 10; step out.step; shot out.ppm"
#![windows_subsystem = "windows"]

mod app;
mod doc;
mod gpu;
mod icons;
mod model;
mod paint;
mod project;
mod settings;
mod soft;
mod view;

use app::App;
use std::num::NonZeroU32;
use std::sync::Arc;
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{Window, WindowId};

type Soft = softbuffer::Surface<Arc<Window>, Arc<Window>>;

struct Win {
    app: App,
    window: Option<Arc<Window>>,
    gpu: Option<gpu::Gpu>,
    soft: Option<Soft>,
}

// a key by its place on the keyboard, so the russian or german layout changes nothing.
// digits, the dot, enter, backspace and escape are fixed; every other key is named as in
// the settings file (L, Tab, Home, F5 ...) and looked up there
fn fixed_key(code: KeyCode) -> Option<char> {
    use KeyCode::*;
    let keys = [
        (Digit0, '0'), (Digit1, '1'), (Digit2, '2'), (Digit3, '3'), (Digit4, '4'), (Digit5, '5'), (Digit6, '6'), (Digit7, '7'),
        (Digit8, '8'), (Digit9, '9'), (Numpad0, '0'), (Numpad1, '1'), (Numpad2, '2'), (Numpad3, '3'), (Numpad4, '4'),
        (Numpad5, '5'), (Numpad6, '6'), (Numpad7, '7'), (Numpad8, '8'), (Numpad9, '9'), (Period, '.'), (Comma, '.'),
        (NumpadDecimal, '.'), (NumpadComma, '.'), (Enter, '\n'), (NumpadEnter, '\n'), (Backspace, '\x08'), (Escape, '\x1b'),
    ];
    keys.iter().find(|(k, _)| *k == code).map(|(_, c)| *c)
}

fn key_name(code: KeyCode) -> String {
    let name = format!("{code:?}");
    name.strip_prefix("Key").unwrap_or(&name).to_string()
}

fn button_name(b: MouseButton) -> Option<&'static str> {
    match b {
        MouseButton::Left => Some("left"),
        MouseButton::Middle => Some("middle"),
        MouseButton::Right => Some("right"),
        _ => None,
    }
}

impl Win {
    fn redraw(&self) {
        if let Some(w) = &self.window {
            w.request_redraw();
        }
    }

    fn paint(&mut self) {
        let Some(w) = &self.window else { return };
        let size = w.inner_size();
        if size.width == 0 || size.height == 0 {
            return;
        }
        self.app.size = (size.width as usize, size.height as usize);
        let canvas = self.app.frame();
        if let Some(g) = &mut self.gpu {
            if g.draw(&canvas) {
                return;
            }
        }
        let Some(s) = &mut self.soft else { return };
        let (Some(nw), Some(nh)) = (NonZeroU32::new(size.width), NonZeroU32::new(size.height)) else { return };
        if s.resize(nw, nh).is_err() {
            return;
        }
        if let Ok(mut buf) = s.buffer_mut() {
            soft::paint(&canvas, &mut buf);
            let _ = buf.present();
        }
    }
}

impl ApplicationHandler for Win {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let (w0, h0) = (self.app.set.n("window.width"), self.app.set.n("window.height"));
        let attrs = Window::default_attributes().with_title("CADaster 0.0.6").with_inner_size(LogicalSize::new(w0, h0));
        let Ok(w) = el.create_window(attrs) else { return el.exit() };
        let w = Arc::new(w);
        let forced_soft = std::env::var("CADASTER_SOFT").is_ok();
        self.gpu = if forced_soft { None } else { gpu::Gpu::new(w.clone(), self.app.set.n("gpu.wait_for_screen") != 0.0, self.app.set.n("gpu.smooth_edges") as u32) };
        match &self.gpu {
            Some(g) => self.app.painter = g.name.clone(),
            None => self.soft = softbuffer::Context::new(w.clone()).and_then(|c| softbuffer::Surface::new(&c, w.clone())).ok(),
        }
        self.window = Some(w);
        self.redraw();
    }

    fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, ev: WindowEvent) {
        match ev {
            WindowEvent::CloseRequested => el.exit(),
            WindowEvent::RedrawRequested => self.paint(),
            WindowEvent::Resized(s) => {
                if let Some(g) = &mut self.gpu {
                    g.resize(s.width, s.height);
                }
                self.redraw();
            }
            WindowEvent::MouseInput { state, button, .. } => {
                let Some(name) = button_name(button) else { return };
                let (x, y) = self.app.mouse_at();
                match state {
                    ElementState::Pressed => self.app.press(x, y, name),
                    ElementState::Released => self.app.release(name),
                }
                self.redraw();
            }
            WindowEvent::ModifiersChanged(m) => {
                let s = m.state();
                self.app.hold = match self.app.set.s("mouse.no_snap_while_held") {
                    "alt" => s.alt_key(),
                    "shift" => s.shift_key(),
                    _ => s.control_key(),
                };
                self.redraw();
            }
            WindowEvent::CursorMoved { position, .. } => {
                if self.app.moved(position.x, position.y) {
                    self.redraw();
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                self.app.wheel(match delta {
                    MouseScrollDelta::LineDelta(_, y) => y as f64,
                    MouseScrollDelta::PixelDelta(p) => p.y / 50.0,
                });
                self.redraw();
            }
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => {
                if self.app.typing_name() {
                    // a name is typed as text, in any layout
                    match event.physical_key {
                        PhysicalKey::Code(KeyCode::Enter | KeyCode::NumpadEnter) => self.app.key('\n'),
                        PhysicalKey::Code(KeyCode::Escape) => self.app.key('\x1b'),
                        PhysicalKey::Code(KeyCode::Backspace) => self.app.key('\x08'),
                        _ => {
                            if let Some(t) = &event.text {
                                self.app.text(t);
                            }
                        }
                    }
                    self.redraw();
                } else if let PhysicalKey::Code(code) = event.physical_key {
                    let c = fixed_key(code).or_else(|| self.app.set.action(&key_name(code)));
                    if let Some(c) = c.filter(|c| !event.repeat || *c == '\x08') {
                        self.app.key(c);
                        self.redraw();
                    }
                }
            }
            _ => {}
        }
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    // the settings file lies next to the program
    let dir = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_path_buf())).unwrap_or_default();
    let set = if a.len() > 2 && a[1] == "--run" { settings::Settings::defaults() } else { settings::Settings::load(&dir.join("cadaster-settings.txt")) };
    let mut app = App::new(set);
    if a.len() > 2 && a[1] == "--run" {
        if let Err(e) = app.script(&a[2]) {
            eprintln!("{e}");
            std::process::exit(1);
        }
        return;
    }
    let mut win = Win { app, window: None, gpu: None, soft: None };
    if let Ok(el) = EventLoop::new() {
        let _ = el.run_app(&mut win);
    }
}
