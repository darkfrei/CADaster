// CADaster, step 2: a sketch on the XY plane drawn with the mouse, sizes, extrude, STEP.
// this file is only the window: it hands the mouse and the keys to app.rs and paints the
// canvas it gets back, with the video card (gpu.rs) or, when there is none, the processor.
//   cadaster --run "rect from 0 0 to 60 40; circle at 30 20 radius 8; extrude height 10; step out.step; shot out.ppm"
//   cadaster --open examples/m20-bolt-set.cdf   (runs the commands of the file, then shows the window)
//   cadaster --open cover.cdf --run "stepall file cover.step"   (opens the file and runs the commands on it, no window)
#![windows_subsystem = "windows"]

// the magic numbers in the program; first, for its macro num!
#[macro_use]
mod gui_numbers;
#[macro_use]
mod numbers_file;
#[macro_use]
mod inner;
mod app;
mod letters;
#[cfg(test)]
mod sketch_hand_tests;
#[cfg(test)]
mod helper_tests;
#[cfg(test)]
mod move_points_tests;
mod piece_tool;
mod helper_tool;
mod parallel_ref;
mod construction;
mod middle;
mod polygon;
mod key_names;
mod keys_window;
mod saving;
#[cfg(test)]
mod saving2_tests;
mod typed_number;
mod typed_entry;
mod arrow_value;
mod touching;
mod line_twins;
mod ctrl_keys;
mod corner_tool;
mod mirror_tool;
mod move_points;
mod pull_ways;
mod lit;
mod new_sketch;
mod plates;
mod about;
mod answers;
#[cfg(test)]
mod about_tests;
#[cfg(test)]
mod face_info_tests;
#[cfg(test)]
mod added_tests;
mod array_panel;
#[cfg(test)]
mod arc_tests;
#[cfg(test)]
mod aux_tests;
#[cfg(test)]
mod colour_tests;
mod catching;
mod chain;
mod code;
mod code_answers;
mod code_files;
mod code_panel;
#[cfg(test)]
mod code_tests;
mod combining;
mod built_with;
mod command_line;
#[cfg(test)]
mod combining_tests;
mod dash;
mod keeping;
#[cfg(test)]
mod lean_tests;
#[cfg(test)]
mod lean_on_tests;
mod backdrop;
mod behind;
mod building;
mod home_copy;
mod cap;
mod look;
mod tint;
mod deleting;
mod shifting;
mod handle;
mod moving;
mod pulling;
mod doc;
mod drawing;
mod dropdown;
#[cfg_attr(not(windows), allow(dead_code))]
mod filedialog;
mod addons;
mod fillet;
mod edge_pick;
mod fillet_panel;
#[cfg(test)]
mod fillet_tests;
mod fullfile;
mod picture;
mod picture_export;
mod thumbnails;
#[cfg(test)]
mod picture_tests;
mod associate;
#[cfg(test)]
mod formats_tests;
mod forms;
mod forms_core;
mod gpu;
mod hole_panel;
mod gpu_bones;
mod icons;
mod icons_paint;
mod icons_set;
mod icons_sheet;
mod library;
mod library_edit;
mod macros;
mod luaml;
mod params;
mod params_form;
mod params_panel;
mod verbs;
mod verbs_files;
#[cfg(test)]
mod hands_tests;
mod verbs_table;
mod mcp;
mod cards;
mod recent;
mod measure;
mod menus;
mod through_panel;
#[cfg(test)]
mod through_tests;
#[cfg(test)]
mod measure_tests;
mod model;
mod move_tool;
#[cfg(test)]
mod move_tests;
#[cfg(test)]
mod names_tests;
#[cfg(test)]
mod objects_tests;
#[cfg(test)]
mod copies_tests;
mod once;
mod one_window;
mod opening;
mod paint;
mod panel_head;
mod panels;
#[cfg(test)]
mod panels_tests;
mod pairs;
#[cfg(test)]
mod parts_tests;
mod places;
mod project;
mod regions;
#[cfg(test)]
mod regions_tests;
#[cfg(test)]
mod curves_tests;
#[cfg(test)]
mod repeats_tests;
mod ribbon;
#[cfg(test)]
mod safe_tests;
mod section;
#[cfg(test)]
mod section_tests;
mod spelling;
mod start_log;
mod ribbon_addons;
mod ribbon_core;
mod ribbon_direct;
mod ribbon_direct_tabs;
mod ribbon_layout;
#[cfg(test)]
mod ribbon_pictures_tests;
mod ribbon_more;
mod ribbon_rows;
mod ribbon_strip;
mod ribbon_builtin;
mod ribbon_sets;
mod screen;
mod mesh_lines;
mod mesh_outline;
mod mesh_panel;
#[cfg(test)]
mod regular_tests;
#[cfg(test)]
mod screen_tests;
mod seams;
mod selection;
#[cfg(test)]
mod selection_tests;
mod settings;
mod settings_window;
mod soft;
mod stepin;
mod stroke_font;
mod protect;
mod step_paint;
mod stepasm;
mod stl;
mod table_list;
mod tables;
#[cfg(test)]
mod deleting_tests;
#[cfg(test)]
mod moving_tests;
#[cfg(test)]
mod window_tests;
#[cfg(test)]
mod first_use_tests;
#[cfg(test)]
mod right_menu_tests;
#[cfg(test)]
mod picked_look_tests;
mod first_use;
mod tie;
mod wall_open;
mod stl_ask;
mod surfaces_view;
mod set_word;
mod export_said;
mod status_lines;
mod times;
mod tree_view;
mod curve_words;
mod curves;
mod curve_tool;
mod view;
mod view_sees;
mod view_places;
mod whats_new;
mod named;
mod finder_places;
mod glide;
mod mends;
mod clipboard;
mod window_words;
mod show;
mod finder;
mod fit;
#[cfg(test)]
mod fit_tests;

use app::App;
use std::num::NonZeroU32;
use std::sync::Arc;
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{Window, WindowId};

type Soft = softbuffer::Surface<Arc<Window>, Arc<Window>>;

struct Win {
    app: App,
    /// when and where the left button went down last, to tell a double click
    last_click: Option<(std::time::Instant, f64, f64)>,
    /// a mouse button is down: a file window waits until it is up
    held: bool,
    window: Option<Arc<Window>>,
    /// the look the system was asked to draw the title bar in
    title: Option<winit::window::Theme>,
    gpu: Option<gpu::Gpu>,
    soft: Option<Soft>,
    /// tool calls of language models that came in over the local port (mcp.rs)
    asked: Option<std::sync::mpsc::Receiver<mcp::Asked>>,
    /// where other starts of the program hand their files over (one_window.rs)
    door: Option<one_window::Door>,
    /// the file given at the start, while the working project it goes to is still built
    later: Option<std::path::PathBuf>,
}

fn key_name(code: KeyCode) -> String {
    let name = format!("{code:?}");
    name.strip_prefix("Key").unwrap_or(&name).to_string()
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
        (NumpadDecimal, '.'), (NumpadComma, '.'), (Minus, '-'), (NumpadSubtract, '-'), (Enter, '\n'), (NumpadEnter, '\n'), (Backspace, '\x08'), (Escape, '\x1b'),
        // F1: the help of the open tool panel (panel_head.rs)
        (F1, crate::panel_head::HELP_KEY),
    ];
    keys.iter().find(|(k, _)| *k == code).map(|(_, c)| *c)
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
        let title = title_theme(&self.app);
        if self.title != title {
            w.set_theme(title);
            self.title = title;
        }
        let named = self.app.window_title();
        if w.title() != named {
            w.set_title(&named);
        }
        self.app.sized(size.width as usize, size.height as usize);
        addons::sheet::unfold_play::tick(&mut self.app, std::time::Instant::now());
        let canvas = self.app.frame();
        if let Some(g) = &mut self.gpu {
            if g.draw(&canvas) {
                start_log::first_picture(&self.app, canvas.solid.len() / 18);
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
            if buf.present().is_ok() {
                start_log::first_picture(&self.app, canvas.solid.len() / 18);
            }
        }
    }
}

// the title bar is drawn by the system: it is asked for a dark or a light one, as the look of the window is
fn title_theme(app: &App) -> Option<winit::window::Theme> {
    Some(if app.set.s("view.theme") == "light" { winit::window::Theme::Light } else { winit::window::Theme::Dark })
}

impl ApplicationHandler for Win {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let (w0, h0) = (self.app.set.n("window.width"), self.app.set.n("window.height"));
        // the sign of the program (art/make_logo.py draws it)
        let icon = winit::window::Icon::from_rgba(include_bytes!("../../../art/icon-64.rgba").to_vec(), 64, 64).ok();
        let attrs = Window::default_attributes().with_window_icon(icon).with_title(self.app.window_title()).with_theme(title_theme(&self.app)).with_inner_size(LogicalSize::new(w0, h0));
        start_log::mark(start_log::Kind::Window, "event loop running", "");
        start_log::doing("making the window");
        let Ok(w) = el.create_window(attrs) else { return el.exit() };
        let w = Arc::new(w);
        start_log::mark(start_log::Kind::Window, "window made", "");
        // a kept size that is the whole screen (`size`): the window fills it again
        if w.current_monitor().is_some_and(|s| s.size() == LogicalSize::new(w0, h0).to_physical::<u32>(w.scale_factor())) {
            w.set_fullscreen(Some(winit::window::Fullscreen::Borderless(None)));
        }
        self.app.theatre.screen = w.current_monitor().map(|m| (m.size().width, m.size().height));
        let forced_soft = std::env::var("CADASTER_SOFT").is_ok();
        self.gpu = if forced_soft { None } else { gpu::Gpu::new(w.clone(), self.app.set.n("gpu.wait_for_screen") != 0.0, self.app.set.n("gpu.smooth_edges") as u32) };
        match &self.gpu {
            Some(g) => self.app.painter = g.name.clone(),
            None => self.soft = softbuffer::Context::new(w.clone()).and_then(|c| softbuffer::Surface::new(&c, w.clone())).ok(),
        }
        if start_log::on() {
            let why = match () {
                _ if self.gpu.is_some() => self.app.painter.clone(),
                _ if forced_soft => String::from("the processor (CADASTER_SOFT)"),
                _ => String::from("the processor (no video card can be used)"),
            };
            start_log::mark(start_log::Kind::Video, "painter chosen", &why);
        }
        self.window = Some(w);
        self.app.unfold.live = true;
        self.app.unfold.card = self.gpu.is_some();
        self.redraw();
    }

    // while an animation plays the window draws again by a timer; else it sleeps until
    // something happens
    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        // `size w h` (window_words.rs)
        self.size_window();
        // a show that plays the window (show.rs)
        let (played, plays) = show::tick(&mut self.app, std::time::Instant::now());
        if played {
            self.redraw();
        }
        // a project that is built beside the window (building.rs)
        let (grown, built) = building::tick(&mut self.app);
        if grown {
            self.redraw();
        }
        // the whole proof of what was cut (behind.rs)
        let (marked, proves) = behind::tick(&mut self.app);
        if marked {
            self.redraw();
        }
        // the exact surfaces of a large mesh (surfaces_view.rs)
        let (coloured, looks) = surfaces_view::tick(&mut self.app);
        if coloured {
            self.redraw();
        }
        // the exact union of two spirals behind the panel Vase (addons/vase/panel.rs)
        let (united, unites) = addons::vase::panel::tick(&mut self.app);
        if united {
            self.redraw();
        }
        self.file_window();
        self.asked();
        self.handed();
        let (draw, next) = addons::sheet::unfold_play::wake(&mut self.app, std::time::Instant::now());
        if draw {
            self.redraw();
        }
        // a view on its way to its goal (glide.rs)
        let (moving, glides) = glide::wake(&mut self.app, std::time::Instant::now());
        if moving {
            self.redraw();
        }
        // the meshes that fit the present zoom (screen.rs)
        // (not for a project that is still built: its bodies are changed by the next command)
        let (finer, look) = if built.is_some() { (false, None) } else { screen::wake(&mut self.app, std::time::Instant::now()) };
        if finer {
            self.redraw();
        }
        if start_log::tick(&mut self.app, finer, look.is_some() || built.is_some()) {
            self.redraw();
        }
        // the working project with its bodies, for the next start (home_copy.rs)
        let copy = home_copy::wake(&mut self.app, std::time::Instant::now());
        // the file of the code was written by an editor (code_files.rs)
        let (ran, code) = if self.held { (false, None) } else { if self.app.show.is_some() { (false, None) } else { code_files::wake(&mut self.app, std::time::Instant::now()) } };
        if ran {
            self.redraw();
        }
        let next = next.into_iter().chain(look).chain(built).chain(proves).chain(unites).chain(looks).chain(copy).chain(code).chain(glides).chain(plays).min();
        el.set_control_flow(next.map_or(ControlFlow::Wait, ControlFlow::WaitUntil));
    }

    // woken by the listener of mcp.rs: a language model asks for something
    // or by the listener of one_window.rs: another start of the program hands a file over
    fn user_event(&mut self, _: &ActiveEventLoop, _: ()) {
        self.asked();
        self.handed();
    }

    fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, ev: WindowEvent) {
        // only what the person does in this window may open a file window
        self.app.file_windows = cfg!(windows);
        // (a view that a key or a click of the person changed glides there; the arrow keys turn it step by step, as a drag does)
        use KeyCode::{ArrowDown, ArrowLeft, ArrowRight, ArrowUp};
        let was = match &ev {
            WindowEvent::MouseInput { .. } | WindowEvent::DroppedFile(_) => Some(false),
            // (a held key repeats: that is no new press)
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed && !event.repeat => Some(matches!(event.physical_key, PhysicalKey::Code(ArrowDown | ArrowLeft | ArrowRight | ArrowUp))),
            _ => None,
        };
        let was = was.and_then(|arrow| {
            if glide::finish(&mut self.app) {
                self.redraw();
            }
            (!arrow).then(|| self.app.glide_ends())
        });
        self.event(el, ev);
        if let Some(was) = was {
            self.app.glide_from(was, true);
        }
        self.app.file_windows = false;
    }
}

impl Win {
    // what language models asked; not while a project is built: they wait until it is there
    fn asked(&mut self) {
        // (what comes from outside waits until a show is over)
        if self.app.building.is_some() || self.app.show.is_some() {
            return;
        }
        let Some(asked) = &self.asked else { return };
        let mut any = false;
        while let Ok((line, answer)) = asked.try_recv() {
            let was = self.app.glide_ends();
            let reply = mcp::answer(&mut self.app, &line);
            self.app.glide_from(was, true);
            self.app.record(&format!("mcp: {}", line.chars().take(160).collect::<String>()));
            let _ = answer.send(reply);
            any = true;
        }
        if any {
            self.redraw();
        }
    }

    // the files that other starts of the program were given open here, and the window comes to the front
    fn handed(&mut self) {
        // (not while a button is down, a file window waits or a project is built: they are taken after it)
        if self.held || self.app.building.is_some() || (self.app.show.is_some() && !show::stands(&self.app)) {
            return;
        }
        if let Some(p) = self.later.take() {
            self.app.open_first(&p);
            self.app.record("file given at the start");
            self.redraw();
        }
        let files = self.door.as_ref().map(|d| d.post.take()).unwrap_or_default();
        if files.is_empty() {
            return;
        }
        // (a file from outside: a stage that only stands goes first)
        show::close(&mut self.app);
        for f in &files {
            self.app.open_any(f);
            self.app.record("file handed over by another start");
        }
        if let Some(w) = &self.window {
            w.set_minimized(false);
            w.focus_window();
        }
        self.redraw();
    }

    // the file window a button asked for (filedialog.rs). It opens here, after the event and its
    // picture, with the mouse button up. The call comes back when it is closed: until then the
    // window of the program is disabled and draws nothing new (Windows keeps the last picture);
    // winit puts the events that come in by then in a queue and gives them afterwards
    #[cfg(windows)]
    fn file_window(&mut self) {
        if self.held {
            return;
        }
        let Some(what) = self.app.file_window.take() else { return };
        let owner = self.window.as_ref().map_or(std::ptr::null_mut(), |w| filedialog::win::owner(w));
        let was = self.app.glide_ends();
        filedialog::ask(&mut self.app, what, &mut |a| filedialog::win::pick(owner, a));
        self.app.glide_from(was, true);
        self.redraw();
    }

    #[cfg(not(windows))]
    fn file_window(&mut self) {}

    // while a show plays the person has Space (pause) and Esc (stop); the mouse and the other keys do nothing. When its last
    // picture stands, the buttons that turn and move the view work too, and Esc, a file or the tab File brings the project back
    fn show_event(&mut self, el: &ActiveEventLoop, ev: &WindowEvent) -> bool {
        match ev {
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed && !event.repeat => {
                match event.physical_key {
                    PhysicalKey::Code(KeyCode::Escape) => show::close(&mut self.app),
                    // (after the script's last line a key ends the pause at once)
                    _ if show::skip_pause(&mut self.app) => {}
                    PhysicalKey::Code(KeyCode::Space) => show::pause(&mut self.app),
                    _ => {}
                }
                self.redraw();
                true
            }
            WindowEvent::CloseRequested => {
                show::stop(&mut self.app, "");
                el.exit();
                true
            }
            WindowEvent::DroppedFile(_) if show::stands(&self.app) => {
                show::close(&mut self.app);
                false
            }
            WindowEvent::MouseWheel { .. } | WindowEvent::CursorMoved { .. } | WindowEvent::ModifiersChanged(_) if show::stands(&self.app) => false,
            WindowEvent::MouseInput { state, button, .. } if show::stands(&self.app) => {
                self.held = *state == ElementState::Pressed;
                !button_name(*button).is_some_and(|name| show::standing_button(&mut self.app, name, self.held))
            }
            WindowEvent::DroppedFile(_) | WindowEvent::MouseInput { .. } | WindowEvent::MouseWheel { .. } | WindowEvent::CursorMoved { .. } | WindowEvent::KeyboardInput { .. } | WindowEvent::ModifiersChanged(_) => true,
            _ => false,
        }
    }

    // Ctrl+V and Ctrl+C (window_words.rs). true: used
    fn clipboard_key(&mut self, ev: &WindowEvent) -> bool {
        let WindowEvent::KeyboardInput { event, .. } = ev else { return false };
        if !self.app.ctrl || event.state != ElementState::Pressed {
            return false;
        }
        match event.physical_key {
            PhysicalKey::Code(KeyCode::KeyV) => {
                self.app.paste();
                self.app.record("paste");
            }
            PhysicalKey::Code(KeyCode::KeyC) if self.app.copy_marked() => self.app.record("copy"),
            _ => return false,
        }
        self.redraw();
        true
    }

    // the window gets the size that was asked for: the drawn area, without the title bar
    fn size_window(&mut self) {
        let Some(w) = self.window.clone() else { return };
        let Some((wide, tall)) = self.app.theatre.size_asked.take() else { return };
        let screen = w.current_monitor().map(|m| m.size());
        if screen.is_some_and(|s| (s.width, s.height) == (wide, tall)) {
            // the whole screen: without a title bar and a task bar in front of it
            w.set_fullscreen(Some(winit::window::Fullscreen::Borderless(None)));
        } else {
            w.set_fullscreen(None);
            w.set_maximized(false);
            let _ = w.request_inner_size(winit::dpi::PhysicalSize::new(wide, tall));
            if let Some(s) = screen.filter(|s| wide > s.width || tall > s.height) {
                self.app.note = format!("! size {wide} {tall}: the screen is only {} x {}; the system may make the window smaller", s.width, s.height);
            }
        }
        if let Err(e) = self.app.keep_window_size(wide, tall, w.scale_factor()) {
            self.app.note = format!("! {e}");
        }
        self.redraw();
    }

    fn event(&mut self, el: &ActiveEventLoop, ev: WindowEvent) {
        if self.app.show.is_some() && self.show_event(el, &ev) {
            return;
        }
        if self.clipboard_key(&ev) {
            return;
        }
        match ev {
            WindowEvent::CloseRequested => el.exit(),
            WindowEvent::Focused(true) => {
                if let Some(d) = &self.door {
                    d.used();
                }
            }
            WindowEvent::RedrawRequested => self.paint(),
            WindowEvent::Resized(s) => {
                if let Some(g) = &mut self.gpu {
                    g.resize(s.width, s.height);
                }
                self.redraw();
            }
            // a project, an example or a STEP file dragged onto the window opens
            WindowEvent::DroppedFile(path) => {
                self.app.open_any(&path);
                self.app.record("file dropped");
                self.redraw();
            }
            WindowEvent::MouseInput { state, button, .. } => {
                self.held = state == ElementState::Pressed;
                let Some(name) = button_name(button) else { return };
                let (x, y) = self.app.mouse_at();
                match state {
                    ElementState::Pressed => {
                        let now = std::time::Instant::now();
                        let again = name == "left" && self.last_click.is_some_and(|(t, px, py)| now.duration_since(t).as_millis() as f64 <= self.app.set.n("mouse.double_click_ms") && (px - x).hypot(py - y) <= self.app.set.n("mouse.click_pixels"));
                        self.last_click = if name == "left" && !again { Some((now, x, y)) } else { None };
                        match again {
                            true => {
                                self.app.double(x, y);
                                self.app.record(&format!("double click {x:.0} {y:.0}"));
                            }
                            false => {
                                self.app.press(x, y, name);
                                self.app.record(&format!("press {name} {x:.0} {y:.0}"));
                            }
                        }
                    }
                    ElementState::Released => {
                        self.app.release(name);
                        self.app.record(&format!("release {name}"));
                    }
                }
                self.redraw();
            }
            WindowEvent::ModifiersChanged(m) => {
                let s = m.state();
                (self.app.ctrl, self.app.shift) = (s.control_key(), s.shift_key());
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
                // (with a button down the view follows the hand: the zoom is at once then)
                self.app.glide.hand = !self.held;
                self.app.wheel(match delta {
                    MouseScrollDelta::LineDelta(_, y) => y as f64,
                    MouseScrollDelta::PixelDelta(p) => p.y / 50.0,
                });
                self.app.glide.hand = false;
                self.redraw();
            }
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => {
                // (a held key repeats: that is no new press)
                if !event.repeat && glide::finish(&mut self.app) {
                    self.redraw();
                }
                // (Ctrl+S saves also while something is typed)
                if self.app.typing_name() && !(self.app.ctrl && event.physical_key == PhysicalKey::Code(KeyCode::KeyS)) {
                    // a name is typed as text, in any layout
                    match event.physical_key {
                        PhysicalKey::Code(KeyCode::Enter | KeyCode::NumpadEnter) => self.app.key('\n'),
                        PhysicalKey::Code(KeyCode::Escape) => self.app.key('\x1b'),
                        PhysicalKey::Code(KeyCode::Backspace) => self.app.key('\x08'),
                        // the command line: its history, the cursor, and the key that opened it
                        PhysicalKey::Code(KeyCode::ArrowUp) if self.app.cline.open => self.app.key(command_line::UP),
                        PhysicalKey::Code(KeyCode::ArrowDown) if self.app.cline.open => self.app.key(command_line::DOWN),
                        PhysicalKey::Code(KeyCode::ArrowLeft) if self.app.cline.open => self.app.key(command_line::LEFT),
                        PhysicalKey::Code(KeyCode::ArrowRight) if self.app.cline.open => self.app.key(command_line::RIGHT),
                        PhysicalKey::Code(KeyCode::Delete) if self.app.cline.open => self.app.key('\x7f'),
                        PhysicalKey::Code(code) if self.app.cline.open && self.app.set.action(&key_name(code)) == Some(command_line::KEY) => self.app.key(command_line::KEY),
                        _ => {
                            if let Some(t) = &event.text {
                                self.app.typed_letters(t);
                            }
                        }
                    }
                    self.redraw();
                } else if let PhysicalKey::Code(code) = event.physical_key {
                    if self.app.window_key(&key_name(code), fixed_key(code), event.repeat) {
                        self.redraw();
                    }
                }
            }
            _ => {}
        }
    }
}

// a newer program file put beside this one as cadaster-update.exe takes its place: the file
// that runs is renamed to cadaster-old.exe (Windows lets a running program be renamed, but
// not overwritten), the update gets its name, and the program starts again from it. So a new
// version can be delivered while the program is open; it is taken at the next start.
fn take_update(args: &[String]) -> bool {
    let Ok(exe) = std::env::current_exe() else { return false };
    let Some(dir) = exe.parent() else { return false };
    let ext = exe.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default();
    let (new, old) = (dir.join(format!("cadaster-update{ext}")), dir.join(format!("cadaster-old{ext}")));
    let _ = std::fs::remove_file(&old);
    if exe == new || !new.exists() {
        return false;
    }
    // an update file that is OLDER than the program that runs is a left-over (the program
    // file itself was replaced meanwhile): it is removed, never taken, so that a start
    // cannot go back to an older version
    let time = |p: &std::path::Path| std::fs::metadata(p).and_then(|m| m.modified()).ok();
    if let (Some(mine), Some(theirs)) = (time(&exe), time(&new)) {
        if theirs <= mine {
            let _ = std::fs::remove_file(&new);
            return false;
        }
    }
    if std::fs::rename(&exe, &old).is_err() {
        return false;
    }
    if std::fs::rename(&new, &exe).is_err() {
        let _ = std::fs::rename(&old, &exe);
        return false;
    }
    std::process::Command::new(&exe).args(&args[1..]).env("CADASTER_UPDATED", "1").spawn().is_ok()
}

/// the words of the command line. `--open file` and `--run "commands"` together, in either order: the file is opened and the
/// commands are run on it, without a window: ["", "--run", commands, file]. A word that means nothing is an error
fn words(a: Vec<String>) -> Result<Vec<String>, String> {
    let (mut run, mut open, mut i) = (None, None, 1);
    if !a.get(1).is_some_and(|w| w == "--run" || w == "--open") {
        return Ok(a);
    }
    while i < a.len() {
        let slot = match a[i].as_str() {
            "--run" => &mut run,
            "--open" => &mut open,
            other => return Err(format!("{other} is not understood after {}. It is: cadaster [--open file] [--run \"commands\"|--run-strict \"commands\"] [--refused fail|ignore|stop]", a[i - 1])),
        };
        if slot.is_some() {
            return Err(format!("{} is given twice", a[i]));
        }
        *slot = Some(a.get(i + 1).cloned().ok_or(format!("{} needs {} after it", a[i], if a[i] == "--run" { "the commands" } else { "a file" }))?);
        i += 2;
    }
    Ok(match (run, open) {
        (Some(r), Some(o)) => vec![a[0].clone(), String::from("--run"), r, o],
        (Some(r), None) => vec![a[0].clone(), String::from("--run"), r],
        (_, Some(o)) => vec![a[0].clone(), String::from("--open"), o],
        _ => a,
    })
}

/// a project file given at the start replaces the working project, when that one can be kept: it is a text this program
/// reads (else it is set aside under another name, which only `open_home` does)
fn takes_the_place(file: &std::path::Path, home: &std::path::Path) -> bool {
    fullfile::ends(&start_log::file_name(file), &fullfile::PROJECTS) && std::fs::read_to_string(home).is_ok_and(|t| keeping::unreadable(&t).is_none())
}

/// opens the given project file in place of the working project without reading that one. false: it was not opened, and
/// the app is as before
fn open_instead(app: &mut App, file: &std::path::Path, home: std::path::PathBuf) -> bool {
    let said = std::mem::take(&mut app.note);
    app.home = Some(home);
    start_log::doing("opening the file given at the start");
    app.open_first(file);
    if app.note.starts_with('!') && app.project.nodes.is_empty() {
        app.home = None;
        app.note = said;
        start_log::mark(start_log::Kind::Files, "the given file was not opened", "the working project is read");
        return false;
    }
    app.building_says(&said);
    if !said.is_empty() && app.building.is_none() {
        app.note = format!("{} | {said}", app.note);
    }
    app.record("file given at the start");
    let how = match () {
        _ if app.building.is_some() => "its commands are run beside the window",
        _ if app.note.contains("built anew from the formula") => "built anew from its formula",
        _ if fullfile::ends(&start_log::file_name(file), &[".cdg"]) => "full file: its bodies taken, nothing replayed",
        _ => "its commands run",
    };
    start_log::mark(start_log::Kind::Files, "file given at the start opened", &format!("{}, {how}; the last project was not replayed", start_log::file_name(file)));
    true
}

/// every `--param` must name a parameter that this text declares: else nothing is run
fn params_declared(app: &App, text: &str) -> Result<(), String> {
    let known = verbs_files::declared_in(text);
    match app.params.iter().find(|p| !known.iter().any(|k| k.eq_ignore_ascii_case(&p.0))) {
        None => Ok(()),
        Some((n, _)) => {
            let near = verbs::nearest(n, known.iter().map(String::as_str)).map(|k| format!("; is it {k}?")).unwrap_or_default();
            Err(format!("--param {n}: there is no such parameter{near} {}. Nothing was run", if known.is_empty() { String::from("(none is declared: params.x = 5)") } else { format!("(declared: {})", known.join(", ")) }))
        }
    }
}

/// opens the file of `--open`: a full file with its bodies, the commands of a text file as if they were typed; and says what it brought
/// with it. An error also when a step of it was refused: what is shown is unfinished then
fn open_given(app: &mut App, file: &str, dir: &std::path::Path) -> Result<(), String> {
    if fullfile::ends(file, &[".cdg"]) {
        app.open_any(std::path::Path::new(file));
        if !app.note.starts_with('!') && !app.params.is_empty() {
            let values = app.params.clone();
            app.set_params(&values);
            println!("--param -> {}", app.note);
        }
        return if app.note.starts_with('!') { Err(app.note.trim_start_matches("! ").to_string()) } else { Ok(()) };
    }
    // code (code.rs): the parameters are its own matter
    if code::is_code(file) {
        let beside = dir.join(file);
        return app.code_given(if std::path::Path::new(file).exists() { std::path::Path::new(file) } else { &beside });
    }
    // (the examples were .txt before 0.0.72: a .bat file that names one still finds it)
    let now = file.strip_suffix(".txt").map_or(file.to_string(), |n| format!("{n}.cdf"));
    let text = std::fs::read_to_string(file).or_else(|_| std::fs::read_to_string(dir.join(file))).or_else(|_| std::fs::read_to_string(dir.join(&now))).map_err(|e| format!("{file}: {e}"))?;
    app.project.imports.beside = std::path::Path::new(file).parent().and_then(|p| std::path::absolute(p).ok());
    if let Some(why) = verbs_files::unreadable(&text) {
        return Err(format!("{file}: {why}"));
    }
    params_declared(app, &text).map_err(|e| format!("{file}: {e}"))?;
    // (a file of commands space:verb { ... }: every command as it is written; those that only set numbers and added files as they are inside)
    let lines: Vec<String> = verbs_files::steps(&text).unwrap_or_else(|| project::entries(&text).into_iter().filter(|l| !l.starts_with('#')).collect());
    let mut refused: Vec<(usize, String, String)> = vec![];
    app.project.begins(&text);
    // the values of the command line, and what the file sets its parameters to, count from the first command
    let mut sets = verbs_files::sets_in(&text);
    sets.retain(|s| !app.params.iter().any(|a| a.0.eq_ignore_ascii_case(&s.0)));
    app.project.hands.params.ahead = [app.params.clone(), sets].concat();
    // (an added file is one entry of several lines: it is run whole)
    let done = lines.iter().enumerate().try_for_each(|(k, l)| {
        app.note.clear();
        let ran = match project::is_added(l) {
            // (the numbers of the file count for its models, never for the program: built_with.rs)
            _ if built_with::is_line(l) => {
                app.note = app.project.run(l).unwrap_or_else(|e| format!("! {e}"));
                println!("{l} -> {}", app.note);
                Ok(())
            }
            true if !app.run(l) => Err(app.note.clone()),
            true => Ok(()),
            false => app.script(l),
        };
        if app.note.starts_with('!') {
            refused.push((k + 1, l.lines().next().unwrap_or("").to_string(), app.note.trim_start_matches("! ").to_string()));
        }
        ran
    });
    app.fit();
    done?;
    let brought = built_with::brought(&app.project);
    if let Some((k, line, why)) = refused.first() {
        let n = refused.len();
        return Err(format!("{file}: WHAT IS SHOWN IS UNFINISHED: {n} of its {} steps {} refused. {}tep {k}, \"{line}\": {why}{}{brought}", lines.len(), if n == 1 { "was" } else { "were" }, if n == 1 { "S" } else { "The first is s" }, if n == 1 { String::new() } else { format!(". Mend this one first: the {} refused after it may only follow from it", if n == 2 { String::from("one") } else { format!("{} others", n - 1) }) }));
    }
    if !brought.is_empty() {
        app.note = format!("{file} opened{brought}");
        println!("{}", app.note);
    }
    Ok(())
}

fn main() {
    let t0 = std::time::Instant::now();
    let mut given: Vec<String> = std::env::args().collect();
    // --param wall=3, any number of them (params.rs): the values of the parameters for this run
    let mut values = vec![];
    while let Some(i) = given.iter().position(|w| w == "--param") {
        match given.get(i + 1).ok_or(String::from("--param needs a name and a value after it: --param wall=3")).and_then(|w| params::given(w)) {
            Ok(v) => values.push(v),
            Err(e) => {
                eprintln!("! {e}");
                std::process::exit(2);
            }
        }
        given.drain(i..i + 2);
    }
    // cadaster --convert old.cdf new.cdf; cadaster --commands [space[:verb]] (verbs_files.rs, verbs.rs)
    if given.get(1).is_some_and(|w| w == "--convert") {
        match (given.get(2), given.get(3), given.len()) {
            (Some(from), Some(to), 4) => match verbs_files::convert(from, to) {
                Ok(said) => println!("{said}"),
                Err(e) => {
                    eprintln!("! {e}");
                    std::process::exit(1);
                }
            },
            _ => {
                eprintln!("It is: cadaster --convert old.cdf new.cdf   (a file in name value pairs is written anew in commands space:verb {{ ... }}; the old file stays)");
                std::process::exit(2);
            }
        }
        return;
    }
    if given.get(1).is_some_and(|w| w == "--commands") {
        if given.get(2).is_some_and(|w| w == "table") {
            println!("{}", verbs::old_and_new());
            return;
        }
        // the language of the scripts on one page (code.rs)
        if given.get(2).is_some_and(|w| w == "card") {
            print!("{}", code::CARD);
            return;
        }
        match verbs::reference(given.get(2).map_or("", String::as_str)) {
            Some(r) => println!("{r}"),
            None => {
                eprintln!("! there is no such command or space. The spaces: {}", verbs::spaces().join(", "));
                std::process::exit(1);
            }
        }
        return;
    }
    let (a, refusals) = match answers::switch(&mut given).and_then(|r| words(given).map(|a| (a, r))) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(2);
        }
    };
    if !(a.len() > 2 && a[1] == "--run") && take_update(&a) {
        return;
    }
    // the settings file lies next to the program
    let dir = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_path_buf())).unwrap_or_default();
    // every start of the window is logged, step by step (start_log.rs)
    if !(a.len() > 1 && (a[1] == "--mcp" || (a.len() > 2 && a[1] == "--run"))) {
        start_log::begin(&dir, t0, &a);
    }
    use start_log::Kind::{Files, OneWindow, Replay, Window};
    // the libraries of standard parts that are data lie in the folder addons (a script reads
    // files only when it says so)
    if !(a.len() > 2 && a[1] == "--run") || a[2].split(';').any(|c| c.trim() == "files") {
        addons::data::read_from(&dir);
    }
    let moved = if a.len() > 2 && a[1] == "--run" { vec![] } else { places::start(&dir) };
    let set = if a.len() > 2 && a[1] == "--run" { settings::Settings::defaults() } else { settings::Settings::load(&dir) };
    // the magic numbers (numbers_file.rs): read before anything is built
    let numbers = if a.len() > 2 && a[1] == "--run" { None } else { numbers_file::load(&dir) };
    // the numbers of the interface (gui_numbers.rs)
    let gui_numbers = if a.len() > 2 && a[1] == "--run" { None } else { gui_numbers::load(&dir) };
    let mut app = App::new(set);
    app.params = values;
    start_log::mark(Files, "folders and settings read", "");
    // a file dropped on the program (or opened with it) comes as the only word
    let dropped = (a.len() == 2 && !a[1].starts_with("--")).then(|| std::path::PathBuf::from(&a[1]));
    // a window that is open already takes the file, and this start is over (one_window.rs). Before anything that takes time
    let mut door = None;
    if app.set.s("app.one_window") != "off" && (a.len() < 2 || dropped.is_some()) {
        start_log::doing("the one-window check");
        match one_window::start(&dir, dropped.as_deref()) {
            one_window::Start::Handed => {
                println!("{}: handed over to the window that is open (setting app.one_window)", a[1]);
                start_log::mark(OneWindow, "one-window check", "found another window, the file is handed to it");
                start_log::end("until the hand-over");
                return;
            }
            one_window::Start::Window(d) => door = d,
        }
        start_log::mark(OneWindow, "one-window check", "no other window took a file, this start is a window");
    }
    if !(a.len() > 2 && a[1] == "--run") {
        app.lib = library::Library::load(&dir, &app.set);
        app.swin.files = true;
        start_log::mark(Files, "library tables read", "");
        app.clock.first = about::first_start(&dir, app.clock.today());
        start_log::mark(Files, "first-start date", "");
        if let Some(p) = app.lib.problem.clone() {
            app.note = format!("! {p}");
        }
        if let Some(p) = numbers.into_iter().chain(gui_numbers).next() {
            app.note = format!("! {p}");
        }
        icons::load_files(&mut app);
        ribbon::load_files(&mut app);
        ribbon::add_note(&mut app, addons::data::problems());
        start_log::mark(Files, "icons and ribbon", "");
    }
    if a.len() > 1 && a[1] == "--mcp" {
        // speaks MCP on stdin and stdout; an open window does the work when there is one,
        // else this process works on project.cadaster itself
        let home = places::project_file(&dir);
        let trouble = app.open_home(home).then(|| app.note.trim_start_matches("! ").to_string());
        if let Some(t) = &trouble {
            eprintln!("{t}");
        }
        let port = app.set.n("mcp.port") as u16;
        mcp::serve(&mut app, port, trouble);
        home_copy::finish(&mut app);
        return;
    }
    if a.len() > 2 && a[1] == "--run" {
        (app.refusals, app.scripts_stop) = (refusals, true);
        let opened = a.get(3).map_or(Ok(()), |f| open_given(&mut app, f, &dir));
        // (a file with a refused step: the commands are run on what there is, but it is no success)
        if let Err(e) = &opened {
            eprintln!("! {e}");
        }
        if opened.is_err() && app.project.recipe().is_empty() {
            std::process::exit(1);
        }
        if a.get(3).is_none() && !app.params.is_empty() {
            if let Err(e) = params_declared(&app, &a[2]) {
                eprintln!("! {e}");
                std::process::exit(1);
            }
            app.project.hands.params.ahead = app.params.clone();
        }
        if let Err(e) = app.script(&a[2]) {
            eprintln!("{e}");
            std::process::exit(1);
        }
        if opened.is_err() {
            std::process::exit(1);
        }
        // a refused line is a failed run (answers.rs)
        if !app.refused.is_empty() && app.on_refusal() != answers::Refused::Ignore {
            eprintln!("{} refused, exit code 1 (set run.refused ignore, or --refused ignore: 0 as before):", if app.refused.len() == 1 { String::from("1 line was") } else { format!("{} lines were", app.refused.len()) });
            app.refused.iter().for_each(|l| eprintln!("  {}", l.lines().next().unwrap_or("")));
            std::process::exit(1);
        }
        return;
    }
    // from here on there is a window
    app.theatre.window = true;
    // the log of this run; the one of the run before is kept as cadaster-log-old.txt
    let log = places::log_file(&dir);
    let _ = std::fs::rename(&log, places::log_old(&dir));
    app.log = Some(log);
    if std::env::var("CADASTER_UPDATED").is_ok() {
        app.note = format!("updated: this is CADaster {} now (the file before is cadaster-old, it is removed at the next start)", env!("CARGO_PKG_VERSION"));
    }
    app.record(&format!("CADaster {} started, drawn by: {}", env!("CARGO_PKG_VERSION"), app.painter));
    if !moved.is_empty() {
        app.record(&places::moved_note(&moved));
    }
    // the project file next to the program: read now, written after every command, so the
    // program opens as it was closed. With --open nothing is read or kept.
    // a project file given at the start takes the place of the working project: that one is not replayed only to be put aside
    // (it goes to project-old.cadaster as it is). Read it after all when the given file cannot be opened
    app.builds_beside = true;
    // the empty start (setting files.start_with): the working project of the last session is put away (recent.rs). A start
    // after an update is no start of the person's: that one goes on where it was
    if app.set.s("files.start_with") != "last" && (a.len() < 2 || dropped.is_some()) && std::env::var("CADASTER_UPDATED").is_err() {
        if let Err(why) = recent::put_away(&mut app, &places::project_file(&dir)) {
            start_log::mark(Files, "the last project is not put away, it is read", &why);
        }
    }
    let mut given = false;
    if let Some(p) = dropped.as_deref().filter(|p| !show::is_show(p) && takes_the_place(p, &places::project_file(&dir))) {
        given = open_instead(&mut app, p, places::project_file(&dir));
    }
    if !given && (a.len() < 2 || dropped.is_some()) {
        let home = places::project_file(&dir);
        // what the files said at the start stays in the status line after the project is read
        let said = std::mem::take(&mut app.note);
        app.open_home(home);
        // (while it is built the project of the window is a picture)
        let beside = app.building.is_some();
        app.building_says(&said);
        let blank = !beside && app.project.recipe().is_empty();
        if !said.is_empty() && !beside {
            app.note = if app.note.is_empty() { said } else { format!("{} | {said}", app.note) };
        }
        // a project nothing was done in yet takes the up axis of the settings
        if blank {
            app.up_from_settings();
        }
        app.record("project file read");
        start_log::mark(Replay, "project in place", if blank { "empty" } else if beside { "it is built beside the window" } else { "" });
    }
    // (a file that is added to the working project waits until that is built)
    let later = dropped.clone().filter(|_| !given && app.building.is_some());
    if let Some(p) = dropped.as_ref().filter(|_| !given && later.is_none()) {
        // what lies in the working project is from the last time: the file takes its place, as project-old.cadaster it is kept
        start_log::doing("opening the file given at the start");
        app.open_first(p);
        app.record("file given at the start");
        start_log::mark(Files, if app.note.starts_with('!') { "file given at the start, with a warning" } else { "file given at the start opened" }, &start_log::file_name(p));
    }
    let mut failed = false;
    // --open file: the commands of a text file are run, then the window shows the result
    if a.len() > 2 && a[1] == "--open" {
        if let Err(e) = open_given(&mut app, &a[2], &dir) {
            // (where there is no window the words go here, and the exit code says it)
            eprintln!("! {e}");
            app.note = format!("! {e}");
            failed = true;
        }
        start_log::mark(Replay, "file of --open run", &start_log::file_name(std::path::Path::new(&a[2])));
    }
    if !moved.is_empty() {
        let text = places::moved_note(&moved);
        app.building_says(&text);
        app.note = if app.note.is_empty() { text } else { format!("{} | {text}", app.note) };
    }
    // what is new in this version, once (whats_new.rs). Not for --open (scripts, lessons) and not over a lesson that is to come
    if !(a.len() > 1 && a[1] == "--open") && !later.as_deref().is_some_and(show::is_show) {
        whats_new::at_start(&mut app, &dir, about::VERSION, whats_new::CHANGELOG);
    }
    let port = app.set.n("mcp.port") as u16;
    let mut win = Win { app, last_click: None, held: false, window: None, title: None, gpu: None, soft: None, asked: None, door, later };
    start_log::doing("starting the event loop of the system");
    let ev = EventLoop::new();
    if ev.is_err() && failed {
        std::process::exit(1);
    }
    if let Ok(el) = ev {
        start_log::mark(Window, "event loop made", "");
        if let Some(d) = &win.door {
            let proxy = el.create_proxy();
            // (a loop that is over cannot be woken: no matter then)
            let proxy = std::sync::Mutex::new(proxy);
            d.post.wakes(move || {
                let _ = proxy.lock().map(|p| p.send_event(()));
            });
        }
        // language models reach this window through the local port (see mcp.rs)
        if port > 0 {
            let (to_window, asked) = std::sync::mpsc::channel();
            let proxy = el.create_proxy();
            match mcp::listen(port, to_window, move || {
                let _ = proxy.send_event(());
            }) {
                Ok(()) => win.asked = Some(asked),
                Err(e) => win.app.record(&e),
            }
        }
        start_log::mark(Window, "local ports", "");
        let _ = el.run_app(&mut win);
    }
    // (a show that still plays ends first: the project of the person is written, not its stage)
    show::stop(&mut win.app, "");
    home_copy::finish(&mut win.app);
    start_log::end("until the window was closed");
}
