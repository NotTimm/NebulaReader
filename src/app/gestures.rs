//! Browser-like scrolling for a page (from NebulaPlayer's `input.rs`).
//!
//! Scrolling: iced moves a scrollable exactly as far as each wheel event
//! says, and stops dead. Here a mouse wheel's steps glide to where they
//! lead (a short ease-out, like Chrome's smooth scrolling), and a touchpad
//! swipe keeps going after the fingers lift, slowing down (a fling). Both
//! are done by feeding the content small pixel scroll events on each
//! frame, so every scrollable inside works unchanged, and iced's own
//! latching keeps a glide on the scrollable it started on.
//!
//! Throttling: a scrollable reports its position on every frame it moves,
//! and each report makes the app rebuild and lay out the whole page.
//! `throttle` holds reports back: one goes through only when it lands in a
//! new bucket (how coarse is up to the page), and the last one once
//! scrolling settles.

use std::collections::VecDeque;
use std::time::{Duration, Instant};

use cosmic::iced::advanced::widget::{tree, Operation, Tree};
use cosmic::iced::advanced::{layout, mouse, overlay, renderer, Clipboard, Layout, Shell, Widget};
use cosmic::iced::widget::image::viewer::WheelSource;
use cosmic::iced::{keyboard, touch, window, Event, Length, Point, Rectangle, Size, Vector};
use cosmic::Element;

/// Pixels one wheel step scrolls (iced's own is 60; browsers use ~100).
const LINE: f32 = 90.0;
/// The same on a comic page fitted to width: the notch `image::Viewer`
/// itself moves by.
const PAGE_LINE: f32 = 120.0;
/// How quickly a wheel step's glide settles: the time constant of its
/// ease-out.
const WHEEL_EASE: f32 = 0.075;
/// How quickly a fling slows: speed falls by e every this many seconds,
/// so a fling travels its starting speed × this far.
const FLING_DECAY: f32 = 0.33;
/// No touchpad event for this long: the fingers have lifted.
const LIFT_GAP: Duration = Duration::from_millis(60);
/// The fling's speed comes from the motion over this last stretch.
const VELOCITY_WINDOW: Duration = Duration::from_millis(100);
/// Slower than this (pixels per second) and a fling doesn't start or stops.
const MIN_FLING: f32 = 180.0;
const MAX_FLING: f32 = 9000.0;
const STOP_SPEED: f32 = 25.0;
/// A held-back scroll report goes through after this long without
/// another.
const SETTLE: Duration = Duration::from_millis(150);

#[derive(Debug, Default)]
enum Motion {
    #[default]
    Idle,
    /// Touchpad events arriving: they pass straight through, and are
    /// sampled for the fling.
    Tracking,
    /// Coasting after a touchpad swipe, in pixels per second.
    Fling { velocity: Vector, last: Instant },
    /// Gliding through wheel steps: how far is still to go.
    Wheel { remaining: Vector, last: Instant },
}

struct State<Message> {
    motion: Motion,
    /// Recent touchpad deltas.
    samples: VecDeque<(Instant, Vector)>,
    /// Where the pointer was when the scroll started; synthetic events go
    /// there, so the glide stays on what was scrolled.
    anchor: Point,
    shift: bool,
    ctrl: bool,
    wheel: WheelSource,
    /// The last throttled report's bucket that went through.
    sent: Option<i32>,
    /// The newest report held back, and when it came.
    held: Option<(Message, Instant)>,
}

impl<Message> Default for State<Message> {
    fn default() -> Self {
        State {
            motion: Motion::Idle,
            samples: VecDeque::new(),
            anchor: Point::ORIGIN,
            shift: false,
            ctrl: false,
            wheel: WheelSource::default(),
            sent: None,
            held: None,
        }
    }
}

pub struct Gestures<'a, Message> {
    content: Element<'a, Message>,
    bucket: Option<Box<dyn Fn(&Message) -> Option<i32> + 'a>>,
    viewer: Option<Viewer>,
}

/// What the content is when it's an `image::Viewer`, where a scroll may
/// mean zooming.
#[derive(Clone, Copy)]
struct Viewer {
    /// Fitted to width: the wheel scrolls the page.
    fitted: bool,
}

/// Wraps `content` in browser-like scrolling.
pub fn gestures<'a, Message>(content: impl Into<Element<'a, Message>>) -> Gestures<'a, Message> {
    Gestures { content: content.into(), bucket: None, viewer: None }
}

impl<'a, Message> Gestures<'a, Message> {
    /// The content is an `image::Viewer`. A touchpad swipe over a zoomed
    /// page glides on; a wheel glides only while the page is `fitted` to
    /// width, and zooms (or whatever the viewer does with it) otherwise.
    /// Ctrl + scroll is the viewer's: it zooms.
    pub fn viewer(mut self, fitted: bool) -> Self {
        self.viewer = Some(Viewer { fitted });
        self
    }

    /// Throttles the content's messages that `bucket` gives a bucket to
    /// (scroll reports): one goes through when its bucket differs from the
    /// last sent, the newest held back once things settle (or at a press
    /// or key, before it).
    pub fn throttle(mut self, bucket: impl Fn(&Message) -> Option<i32> + 'a) -> Self {
        self.bucket = Some(Box::new(bucket));
        self
    }
}

/// Keeps a page's widget state (scrolling, above all) apart from other
/// pages'. iced matches widgets by their place, so two pages built alike
/// would share it, and the new page's scrollable even takes over the old
/// one's id, which `scroll_to` then doesn't find.
pub fn separate_page<'a, Message: 'static>(
    name: &'static str,
    page: impl Into<Element<'a, Message>>,
) -> Element<'a, Message> {
    cosmic::widget::id_container(page.into(), cosmic::widget::Id::new(name)).into()
}

/// Copies what `from` asked of the shell, other than its messages, onto
/// `to`.
fn forward<Message>(to: &mut Shell<'_, Message>, from: &Shell<'_, Message>) {
    if from.is_event_captured() {
        to.capture_event();
    }
    to.request_redraw_at(from.redraw_request());
    if from.is_layout_invalid() {
        to.invalidate_layout();
    }
    if from.are_widgets_invalid() {
        to.invalidate_widgets();
    }
    to.request_input_method(from.input_method());
}

impl Viewer {
    /// Whether a scroll is movement to smooth, rather than the viewer's to
    /// handle as it comes. A Windows touchpad sends lines too, but the
    /// system already keeps its swipes going.
    fn glides(self, delta: &mouse::ScrollDelta, physical_wheel: bool, ctrl: bool) -> bool {
        match delta {
            mouse::ScrollDelta::Lines { .. } => self.fitted && physical_wheel,
            mouse::ScrollDelta::Pixels { .. } => self.fitted || !ctrl,
        }
    }
}

/// A wheel event's movement in pixels, the way scrollables read it.
fn pixels(delta: &mouse::ScrollDelta, shift: bool, line: f32) -> Vector {
    match *delta {
        mouse::ScrollDelta::Lines { x, y } => {
            // Shift turns the wheel sideways (macOS does that itself).
            let (x, y) = if shift && !cfg!(target_os = "macos") { (y, x) } else { (x, y) };
            Vector::new(x * line, y * line)
        }
        mouse::ScrollDelta::Pixels { x, y } => Vector::new(x, y),
    }
}

fn length(v: Vector) -> f32 {
    (v.x * v.x + v.y * v.y).sqrt()
}

impl<Message> State<Message> {
    /// The touchpad's speed over its last few events, in pixels per second.
    fn release_velocity(&self) -> Vector {
        let Some(&(last, _)) = self.samples.back() else { return Vector::ZERO };
        let recent: Vec<_> = self.samples.iter().filter(|(t, _)| last.duration_since(*t) <= VELOCITY_WINDOW).collect();
        let first = recent.first().map_or(last, |(t, _)| *t);
        // Each event is the motion since the one before, so the stretch
        // covered is one event interval longer than first-to-last.
        let interval = if recent.len() > 1 {
            last.duration_since(first).as_secs_f32() / (recent.len() - 1) as f32
        } else {
            1.0 / 60.0
        };
        let span = last.duration_since(first).as_secs_f32() + interval;
        let sum = recent.iter().fold(Vector::ZERO, |acc, (_, d)| acc + *d);
        let v = Vector::new(sum.x / span, sum.y / span);
        let speed = length(v);
        if speed > MAX_FLING {
            v * (MAX_FLING / speed)
        } else {
            v
        }
    }
}

impl<'a, Message: Clone + 'static> Gestures<'a, Message> {
    /// Passes the content's `messages` on, throttled.
    fn pass(&self, state: &mut State<Message>, messages: Vec<Message>, shell: &mut Shell<'_, Message>) {
        let Some(bucket) = &self.bucket else {
            messages.into_iter().for_each(|m| shell.publish(m));
            return;
        };
        for m in messages {
            match bucket(&m) {
                Some(b) if state.sent != Some(b) => {
                    state.sent = Some(b);
                    state.held = None;
                    shell.publish(m);
                }
                Some(_) => {
                    let now = Instant::now();
                    state.held = Some((m, now));
                    shell.request_redraw_at(window::RedrawRequest::At(now + SETTLE));
                }
                None => shell.publish(m),
            }
        }
    }

    /// Sends the held-back report now.
    fn flush(state: &mut State<Message>, shell: &mut Shell<'_, Message>) {
        if let Some((m, _)) = state.held.take() {
            shell.publish(m);
        }
    }
}

impl<'a, Message: Clone + 'static> Widget<Message, cosmic::Theme, cosmic::Renderer> for Gestures<'a, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State<Message>>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::<Message>::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&mut self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_mut(&mut self.content));
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &cosmic::Renderer, limits: &layout::Limits) -> layout::Node {
        self.content.as_widget_mut().layout(&mut tree.children[0], renderer, limits)
    }

    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &cosmic::Renderer, operation: &mut dyn Operation) {
        self.content.as_widget_mut().operate(&mut tree.children[0], layout, renderer, operation);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &cosmic::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let state = tree.state.downcast_mut::<State<Message>>();
        let content = &mut tree.children[0];

        match event {
            Event::Keyboard(keyboard::Event::ModifiersChanged(m)) => {
                state.shift = m.shift();
                state.ctrl = m.control();
            }
            // A pinch takes over from a glide.
            Event::Mouse(mouse::Event::WheelZoomed { .. }) => state.motion = Motion::Idle,
            // Any press or key stops a glide, as in a browser. The app
            // learns where the page is first: a click may leave it.
            Event::Mouse(mouse::Event::ButtonPressed(_)) | Event::Touch(touch::Event::FingerPressed { .. }) => {
                state.motion = Motion::Idle;
                Self::flush(state, shell);
            }
            Event::Keyboard(keyboard::Event::KeyPressed { .. }) => {
                state.motion = Motion::Idle;
                Self::flush(state, shell);
            }
            _ => {}
        }

        let mut messages = Vec::new();
        let mut local = Shell::new(&mut messages);

        if let Event::Mouse(mouse::Event::WheelScrolled { delta }) = event {
            let now = Instant::now();
            let physical = state.wheel.is_physical_wheel(delta, now);
            let glides = self.viewer.is_none_or(|v| v.glides(delta, physical, state.ctrl));
            if !glides {
                state.motion = Motion::Idle;
            } else if let Some(at) = cursor.position_over(bounds) {
                match delta {
                    mouse::ScrollDelta::Pixels { .. } => {
                        // A touchpad: the content follows the fingers
                        // exactly; only what happens after they lift
                        // is ours.
                        if !matches!(state.motion, Motion::Tracking) {
                            state.samples.clear();
                            state.anchor = at;
                        }
                        state.motion = Motion::Tracking;
                        state.samples.push_back((now, pixels(delta, state.shift, LINE)));
                        while state.samples.len() > 32 {
                            state.samples.pop_front();
                        }
                        shell.request_redraw();
                    }
                    mouse::ScrollDelta::Lines { .. } => {
                        // A fitted page has no sideways to turn to.
                        let step = match self.viewer {
                            Some(_) => pixels(delta, false, PAGE_LINE),
                            None => pixels(delta, state.shift, LINE),
                        };
                        state.motion = match std::mem::take(&mut state.motion) {
                            // Steps while gliding add up, so a quick
                            // spin of the wheel goes further, faster.
                            Motion::Wheel { remaining, last } => Motion::Wheel { remaining: remaining + step, last },
                            _ => {
                                state.anchor = at;
                                Motion::Wheel { remaining: step, last: now }
                            }
                        };
                        shell.capture_event();
                        shell.request_redraw();
                        return;
                    }
                }
            }
        }

        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            let now = *now;
            match state.held.as_ref().map(|(_, at)| *at) {
                Some(at) if now.saturating_duration_since(at) >= SETTLE => Self::flush(state, shell),
                Some(at) => shell.request_redraw_at(window::RedrawRequest::At(at + SETTLE)),
                None => {}
            }
            let mut step = Vector::ZERO;
            match &mut state.motion {
                Motion::Idle => {}
                Motion::Tracking => {
                    let last = state.samples.back().map_or(now, |(t, _)| *t);
                    if now.saturating_duration_since(last) >= LIFT_GAP {
                        let velocity = state.release_velocity();
                        state.samples.clear();
                        state.motion = if length(velocity) >= MIN_FLING {
                            Motion::Fling { velocity, last: now }
                        } else {
                            Motion::Idle
                        };
                    }
                    shell.request_redraw();
                }
                Motion::Fling { velocity, last } => {
                    let dt = now.saturating_duration_since(*last).as_secs_f32().min(0.05);
                    *last = now;
                    // The distance covered over dt with exponentially
                    // falling speed.
                    let decay = (-dt / FLING_DECAY).exp();
                    let travelled = FLING_DECAY * (1.0 - decay);
                    step = Vector::new(velocity.x * travelled, velocity.y * travelled);
                    *velocity = Vector::new(velocity.x * decay, velocity.y * decay);
                    if length(*velocity) < STOP_SPEED {
                        state.motion = Motion::Idle;
                    } else {
                        shell.request_redraw();
                    }
                }
                Motion::Wheel { remaining, last } => {
                    let dt = now.saturating_duration_since(*last).as_secs_f32().min(0.05);
                    *last = now;
                    let part = 1.0 - (-dt / WHEEL_EASE).exp();
                    step = Vector::new(remaining.x * part, remaining.y * part);
                    *remaining = *remaining - step;
                    if length(*remaining) < 0.5 {
                        step = step + *remaining;
                        state.motion = Motion::Idle;
                    } else {
                        shell.request_redraw();
                    }
                }
            }
            if step != Vector::ZERO {
                let scroll = Event::Mouse(mouse::Event::WheelScrolled {
                    delta: mouse::ScrollDelta::Pixels { x: step.x, y: step.y },
                });
                let at = mouse::Cursor::Available(state.anchor);
                self.content
                    .as_widget_mut()
                    .update(content, &scroll, layout, at, renderer, clipboard, &mut local, viewport);
            }
        }

        self.content
            .as_widget_mut()
            .update(content, event, layout, cursor, renderer, clipboard, &mut local, viewport);
        forward(shell, &local);
        drop(local);
        self.pass(state, messages, shell);
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &cosmic::Renderer,
    ) -> mouse::Interaction {
        self.content.as_widget().mouse_interaction(&tree.children[0], layout, cursor, viewport, renderer)
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut cosmic::Renderer,
        theme: &cosmic::Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        self.content.as_widget().draw(&tree.children[0], renderer, theme, style, layout, cursor, viewport);
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &cosmic::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, cosmic::Theme, cosmic::Renderer>> {
        self.content.as_widget_mut().overlay(&mut tree.children[0], layout, renderer, viewport, translation)
    }

    fn drag_destinations(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        renderer: &cosmic::Renderer,
        dnd_rectangles: &mut cosmic::iced::advanced::clipboard::DndDestinationRectangles,
    ) {
        self.content.as_widget().drag_destinations(&tree.children[0], layout, renderer, dnd_rectangles);
    }
}

impl<'a, Message: Clone + 'static> From<Gestures<'a, Message>> for Element<'a, Message> {
    fn from(g: Gestures<'a, Message>) -> Self {
        Element::new(g)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn release_velocity_is_recent_motion_over_time() {
        let mut s = State::<()>::default();
        let t0 = Instant::now();
        // 10 px every 10 ms: 1000 px/s.
        for i in 0..20u64 {
            s.samples.push_back((t0 + Duration::from_millis(10 * i), Vector::new(0.0, 10.0)));
        }
        let v = s.release_velocity();
        assert!((v.y - 1000.0).abs() < 1.0, "{v:?}");
        assert_eq!(v.x, 0.0);
    }

    /// What iced does with the widget tree each time the app is redrawn.
    fn redraw(tree: &mut Tree, mut page: Element<'_, ()>) {
        let named = tree.take_all_named();
        tree::NAMED.with(|n| *n.borrow_mut() = named);
        tree.diff(page.as_widget_mut());
        tree::NAMED.with(|n| n.borrow_mut().clear());
    }

    fn gesture_state(tree: &mut Tree) -> Option<&mut State<()>> {
        if tree.tag == tree::Tag::of::<State<()>>() {
            return Some(tree.state.downcast_mut());
        }
        tree.children.iter_mut().find_map(gesture_state)
    }

    #[test]
    fn pages_built_alike_keep_their_state_apart() {
        fn page(name: &'static str) -> Element<'static, ()> {
            let list = cosmic::widget::scrollable(cosmic::widget::Space::new());
            let column = cosmic::widget::Column::new().push(gestures(list));
            // Inside the window's own containers, as in the app.
            let page = separate_page(name, cosmic::widget::container(column));
            separate_page("window", cosmic::widget::Column::new().push(page))
        }
        let mut tree = Tree::new(&page("library"));
        redraw(&mut tree, page("library"));
        gesture_state(&mut tree).unwrap().shift = true;
        redraw(&mut tree, page("library"));
        assert!(gesture_state(&mut tree).unwrap().shift, "kept on the same page");
        redraw(&mut tree, page("series"));
        assert!(!gesture_state(&mut tree).unwrap().shift, "carried over to another page");
    }

    #[test]
    fn a_page_viewer_keeps_its_zooming() {
        let wheel = mouse::ScrollDelta::Lines { x: 0.0, y: -1.0 };
        let touchpad = mouse::ScrollDelta::Pixels { x: 0.0, y: -10.0 };
        let (zoomed, fitted) = (Viewer { fitted: false }, Viewer { fitted: true });
        // The wheel zooms, except on a page fitted to width.
        assert!(!zoomed.glides(&wheel, true, false));
        assert!(fitted.glides(&wheel, true, false));
        // A touchpad moves a zoomed page, and zooms it with Ctrl.
        assert!(zoomed.glides(&touchpad, false, false));
        assert!(!zoomed.glides(&touchpad, false, true));
        assert!(fitted.glides(&touchpad, false, false));
        // A Windows touchpad's lines are the viewer's own.
        assert!(!fitted.glides(&wheel, false, false));
    }

    #[test]
    fn wheel_steps_turn_sideways_with_shift() {
        let d = mouse::ScrollDelta::Lines { x: 0.0, y: -1.0 };
        assert_eq!(pixels(&d, false, LINE), Vector::new(0.0, -LINE));
        if !cfg!(target_os = "macos") {
            assert_eq!(pixels(&d, true, LINE), Vector::new(-LINE, 0.0));
        }
    }
}
