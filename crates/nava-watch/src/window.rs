//! The window: winit's events, and the pixels put on it by softbuffer.

use std::num::NonZeroU32;
use std::rc::Rc;
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

use softbuffer::{Context, Surface};
use winit::application::ApplicationHandler;
use winit::dpi::{LogicalSize, PhysicalPosition};
use winit::event::{ElementState, KeyEvent, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, OwnedDisplayHandle};
use winit::keyboard::{Key, NamedKey};
use winit::window::{Window, WindowId};

use crate::feed::{self, Told, Which};
use crate::paint::Paint;
use crate::show::{Show, Wish};

/// The window's first size, in the system's points.
const SIZE: (f64, f64) = (1280.0, 760.0);
/// The smallest in which all can be read.
const LEAST: (f64, f64) = (960.0, 540.0);
/// From one picture to the next while something moves.
const PICTURE: Duration = Duration::from_millis(33);

/// The thread of the game has sent something.
struct Woken;

type Shown = (Rc<Window>, Surface<OwnedDisplayHandle, Rc<Window>>);

struct App {
    show: Show,
    told: Receiver<Told>,
    context: Context<OwnedDisplayHandle>,
    shown: Option<Shown>,
    paint: Paint,
    mouse: PhysicalPosition<f64>,
    shift: bool,
    ticked: Instant,
    fault: Option<String>,
}

/// What a key asks for; none for a key that means nothing here.
fn wish(key: &Key) -> Option<Wish> {
    Some(match key.as_ref() {
        Key::Named(NamedKey::Space) => Wish::Toggle,
        Key::Named(NamedKey::ArrowLeft) => Wish::Step(-1),
        Key::Named(NamedKey::ArrowRight) => Wish::Step(1),
        Key::Named(NamedKey::PageUp) => Wish::Step(-20),
        Key::Named(NamedKey::PageDown) => Wish::Step(20),
        Key::Named(NamedKey::Home) => Wish::First,
        Key::Named(NamedKey::End) => Wish::Live,
        Key::Named(NamedKey::ArrowUp) => Wish::Speed { up: true },
        Key::Named(NamedKey::ArrowDown) => Wish::Speed { up: false },
        // the same keys with the Ukrainian layout on
        Key::Character("[" | "х") => Wish::Turn(-1),
        Key::Character("]" | "ї") => Wish::Turn(1),
        _ => return None,
    })
}

impl App {
    fn open(&mut self, events: &ActiveEventLoop) -> Result<(), String> {
        let looks = Window::default_attributes()
            .with_title(self.show.words().window)
            .with_inner_size(LogicalSize::new(SIZE.0, SIZE.1))
            .with_min_inner_size(LogicalSize::new(LEAST.0, LEAST.1));
        let window = events.create_window(looks).map_err(|e| e.to_string())?;
        let window = Rc::new(window);
        let surface = Surface::new(&self.context, window.clone()).map_err(|e| e.to_string())?;
        window.request_redraw();
        self.shown = Some((window, surface));
        Ok(())
    }

    fn redraw(&mut self) -> Result<(), String> {
        let Some((window, surface)) = &mut self.shown else {
            return Ok(());
        };
        let size = window.inner_size();
        let (Some(w), Some(h)) = (NonZeroU32::new(size.width), NonZeroU32::new(size.height)) else {
            return Ok(());
        };
        self.paint.fit(size.width as usize, size.height as usize);
        self.show.draw(&mut self.paint);
        surface.resize(w, h).map_err(|e| e.to_string())?;
        let mut buffer = surface.buffer_mut().map_err(|e| e.to_string())?;
        buffer.copy_from_slice(&self.paint.pixels);
        buffer.present().map_err(|e| e.to_string())
    }

    fn ask_redraw(&self) {
        if let Some((window, _)) = &self.shown {
            window.request_redraw();
        }
    }

    fn stop(&mut self, events: &ActiveEventLoop, fault: String) {
        self.fault = Some(fault);
        events.exit();
    }

    /// Lets the time since the last call go by.
    fn tick(&mut self) {
        let now = Instant::now();
        let ms = now.duration_since(self.ticked).as_millis() as u32;
        self.ticked += Duration::from_millis(u64::from(ms));
        self.show.tick(ms);
    }

    fn press(&mut self, events: &ActiveEventLoop, event: &KeyEvent) {
        match &event.logical_key {
            Key::Named(NamedKey::Escape) => events.exit(),
            Key::Named(NamedKey::Tab) => self.show.wish(Wish::Reason { back: self.shift }),
            key => {
                if let Some(wish) = wish(key) {
                    self.show.wish(wish);
                }
            }
        }
        self.tick();
        self.ask_redraw();
    }
}

impl ApplicationHandler<Woken> for App {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        if self.shown.is_none() {
            if let Err(fault) = self.open(events) {
                self.stop(events, fault);
            }
        }
    }

    fn user_event(&mut self, _: &ActiveEventLoop, _: Woken) {
        let words = self.show.words().window;
        let mut new = false;
        for told in self.told.try_iter() {
            new |= !matches!(told, Told::Caught);
            self.show.hear(told);
        }
        let now = self.show.words().window;
        if let Some((window, _)) = self.shown.as_ref().filter(|_| now != words) {
            window.set_title(now);
        }
        if new {
            self.tick();
            self.ask_redraw();
        }
    }

    fn window_event(&mut self, events: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => events.exit(),
            WindowEvent::Resized(_) => self.ask_redraw(),
            WindowEvent::ModifiersChanged(held) => self.shift = held.state().shift_key(),
            WindowEvent::CursorMoved { position, .. } => self.mouse = position,
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Left,
                ..
            } => {
                self.show.click(&self.paint, self.mouse.x, self.mouse.y);
                self.tick();
                self.ask_redraw();
            }
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => {
                self.press(events, &event);
            }
            WindowEvent::RedrawRequested => {
                if let Err(fault) = self.redraw() {
                    self.stop(events, fault);
                }
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, events: &ActiveEventLoop) {
        let moved = self.show.moving();
        let before = self.show.playback.at();
        self.tick();
        if moved || before != self.show.playback.at() {
            self.ask_redraw();
        }
        let next = self.show.next_in();
        let next = next.map(|ms| Duration::from_millis(ms.into()));
        let wait = match self.show.moving() {
            true => Some(next.map_or(PICTURE, |n| n.min(PICTURE))),
            false => next,
        };
        events.set_control_flow(match wait {
            Some(wait) => ControlFlow::WaitUntil(self.ticked + wait),
            None => ControlFlow::Wait,
        });
    }
}

/// Opens the window and stays until it is closed.
pub fn run(show: Show, which: Which, packs: nava_mcp::Packs) -> Result<(), String> {
    let events = EventLoop::<Woken>::with_user_event();
    let events = { events }.build().map_err(|e| e.to_string())?;
    let context = Context::new(events.owned_display_handle()).map_err(|e| e.to_string())?;
    let proxy = events.create_proxy();
    // it fails only when the window is closed, and then the thread ends by itself
    let told = feed::start(which, packs, move || drop(proxy.send_event(Woken)));
    let mut app = App {
        show,
        told,
        context,
        shown: None,
        paint: Paint::new(0, 0),
        mouse: PhysicalPosition::new(-1.0, -1.0),
        shift: false,
        ticked: Instant::now(),
        fault: None,
    };
    events.run_app(&mut app).map_err(|e| e.to_string())?;
    app.fault.map_or(Ok(()), Err)
}
