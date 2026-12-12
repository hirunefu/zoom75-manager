//! A one-line text field that works with input methods.
use super::look::look;
use gpui::{
    App, Bounds, ClipboardItem, Context, CursorStyle, ElementInputHandler, Entity, EntityInputHandler, EventEmitter, FocusHandle, Focusable, KeyBinding, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, Render, ShapedLine, SharedString, Subscription, TextAlign, TextRun, UTF16Selection, UnderlineStyle, Window, actions,
    canvas, div, fill, point, prelude::*, px, size,
};
use std::ops::Range;
use unicode_segmentation::UnicodeSegmentation;

actions!(input, [Backspace, Delete, Left, Right, SelectLeft, SelectRight, SelectAll, Home, End, SelectHome, SelectEnd, Paste, Cut, Copy, Submit, Leave]);

/// Where keys are text, not the window's shortcuts. Stopping the key event there would also stop the text.
pub const CONTEXT: &str = "Input";

pub fn bind(cx: &mut App) {
    let on = Some(CONTEXT);
    cx.bind_keys([
        KeyBinding::new("backspace", Backspace, on),
        KeyBinding::new("delete", Delete, on),
        KeyBinding::new("left", Left, on),
        KeyBinding::new("right", Right, on),
        KeyBinding::new("shift-left", SelectLeft, on),
        KeyBinding::new("shift-right", SelectRight, on),
        KeyBinding::new("home", Home, on),
        KeyBinding::new("end", End, on),
        KeyBinding::new("shift-home", SelectHome, on),
        KeyBinding::new("shift-end", SelectEnd, on),
        KeyBinding::new("ctrl-a", SelectAll, on),
        KeyBinding::new("ctrl-v", Paste, on),
        KeyBinding::new("ctrl-x", Cut, on),
        KeyBinding::new("ctrl-c", Copy, on),
        KeyBinding::new("enter", Submit, on),
        KeyBinding::new("escape", Leave, on),
    ]);
}

pub enum InputEvent {
    Change,
    /// Enter was pressed.
    Submit,
    Blur,
}

pub struct Input {
    focus: FocusHandle,
    text: SharedString,
    placeholder: SharedString,
    limit: usize,
    align: TextAlign,
    selected: Range<usize>,
    reversed: bool,
    marked: Option<Range<usize>>,
    line: Option<ShapedLine>,
    /// Where the text starts in the window, after scrolling.
    origin: Point<Pixels>,
    scroll: Pixels,
    selecting: bool,
    _blur: Subscription,
}

impl EventEmitter<InputEvent> for Input {}

impl Input {
    pub fn new(text: impl Into<SharedString>, placeholder: impl Into<SharedString>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle().tab_stop(true);
        let blur = cx.on_blur(&focus, window, |this, _, cx| {
            this.marked = None;
            this.selected = this.text.len()..this.text.len();
            cx.emit(InputEvent::Blur);
            cx.notify();
        });
        let text = text.into();
        Self {
            focus,
            selected: text.len()..text.len(),
            text,
            placeholder: placeholder.into(),
            limit: usize::MAX,
            align: TextAlign::Left,
            reversed: false,
            marked: None,
            line: None,
            origin: Point::default(),
            scroll: px(0.),
            selecting: false,
            _blur: blur,
        }
    }

    /// Holds at most this many characters.
    pub fn limit(mut self, limit: usize) -> Self {
        self.limit = limit;
        self
    }

    pub fn right_aligned(mut self) -> Self {
        self.align = TextAlign::Right;
        self
    }

    pub fn text(&self) -> &SharedString {
        &self.text
    }

    pub fn set_text(&mut self, text: impl Into<SharedString>, window: &Window, cx: &mut Context<Self>) {
        self.text = text.into();
        self.selected = self.text.len()..self.text.len();
        self.marked = None;
        window.notify_text_input_changed(&self.focus);
        cx.notify();
    }

    fn cursor(&self) -> usize {
        if self.reversed { self.selected.start } else { self.selected.end }
    }

    fn move_to(&mut self, at: usize, window: &Window, cx: &mut Context<Self>) {
        self.selected = at..at;
        self.reversed = false;
        window.notify_text_selection_changed(&self.focus);
        cx.notify();
    }

    fn select_to(&mut self, at: usize, window: &Window, cx: &mut Context<Self>) {
        let anchor = if self.reversed { self.selected.end } else { self.selected.start };
        self.reversed = at < anchor;
        self.selected = at.min(anchor)..at.max(anchor);
        window.notify_text_selection_changed(&self.focus);
        cx.notify();
    }

    fn before(&self, at: usize) -> usize {
        self.text.grapheme_indices(true).map(|(i, _)| i).take_while(|i| *i < at).last().unwrap_or(0)
    }

    fn after(&self, at: usize) -> usize {
        self.text.grapheme_indices(true).map(|(i, _)| i).find(|i| *i > at).unwrap_or(self.text.len())
    }

    fn remove(&mut self, to: usize, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected.is_empty() {
            self.select_to(to, window, cx);
        }
        self.replace_text_in_range(None, "", window, cx);
    }

    fn copy(&self, cx: &mut Context<Self>) {
        if !self.selected.is_empty() {
            cx.write_to_clipboard(ClipboardItem::new_string(self.text[self.selected.clone()].to_string()));
        }
    }

    fn at_mouse(&self, at: Point<Pixels>) -> usize {
        self.line.as_ref().filter(|_| !self.text.is_empty()).map_or(0, |l| l.closest_index_for_x(at.x - self.origin.x))
    }

    fn mouse_down(&mut self, e: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let at = self.at_mouse(e.position);
        match e.click_count {
            1 if e.modifiers.shift => self.select_to(at, window, cx),
            1 => self.move_to(at, window, cx),
            _ => {
                self.selected = 0..self.text.len();
                self.reversed = false;
                cx.notify();
            }
        }
        self.selecting = e.click_count == 1;
    }

    fn utf8(&self, at: usize) -> usize {
        let mut units = 0;
        self.text.char_indices().find(|(_, c)| {
            let here = units >= at;
            units += c.len_utf16();
            here
        }).map_or(self.text.len(), |(i, _)| i)
    }

    fn utf16(&self, at: usize) -> usize {
        self.text[..at].encode_utf16().count()
    }

    fn range8(&self, r: &Range<usize>) -> Range<usize> {
        self.utf8(r.start)..self.utf8(r.end)
    }

    fn range16(&self, r: &Range<usize>) -> Range<usize> {
        self.utf16(r.start)..self.utf16(r.end)
    }

    fn splice(&mut self, range: Option<Range<usize>>, new: &str) -> Range<usize> {
        let range = range.map(|r| self.range8(&r)).or(self.marked.clone()).unwrap_or(self.selected.clone());
        self.text = [&self.text[..range.start], new, &self.text[range.end..]].concat().into();
        range.start..range.start + new.len()
    }
}

impl EntityInputHandler for Input {
    fn text_for_range(&mut self, range: Range<usize>, actual: &mut Option<Range<usize>>, _: &mut Window, _: &mut Context<Self>) -> Option<String> {
        let range = self.range8(&range);
        *actual = Some(self.range16(&range));
        Some(self.text[range].to_string())
    }

    fn selected_text_range(&mut self, _: bool, _: &mut Window, _: &mut Context<Self>) -> Option<UTF16Selection> {
        Some(UTF16Selection { range: self.range16(&self.selected), reversed: self.reversed })
    }

    fn set_selected_text_range(&mut self, range: Range<usize>, window: &mut Window, cx: &mut Context<Self>) {
        self.selected = self.range8(&range);
        self.reversed = false;
        window.notify_text_selection_changed(&self.focus);
        cx.notify();
    }

    fn text_length_utf16(&mut self, _: &mut Window, _: &mut Context<Self>) -> Option<usize> {
        Some(self.utf16(self.text.len()))
    }

    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        self.marked.as_ref().map(|r| self.range16(r))
    }

    fn unmark_text(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.marked = None;
        window.notify_text_input_changed(&self.focus);
        cx.notify();
    }

    fn replace_text_in_range(&mut self, range: Option<Range<usize>>, new: &str, window: &mut Window, cx: &mut Context<Self>) {
        let old = self.text.clone();
        let put = self.splice(range, &new.replace(['\r', '\n', '\t'], " "));
        self.marked = None;
        self.selected = put.end..put.end;
        if let Some((end, _)) = self.text.char_indices().nth(self.limit) {
            self.text = self.text[..end].to_owned().into();
            self.selected = put.end.min(end)..put.end.min(end);
        }
        self.reversed = false;
        window.notify_text_input_changed(&self.focus);
        if self.text != old || !new.is_empty() {
            cx.emit(InputEvent::Change);
        }
        cx.notify();
    }

    fn replace_and_mark_text_in_range(&mut self, range: Option<Range<usize>>, new: &str, selected: Option<Range<usize>>, window: &mut Window, cx: &mut Context<Self>) {
        let put = self.splice(range, new);
        self.marked = (!new.is_empty()).then(|| put.clone());
        self.selected = match selected {
            Some(s) => {
                let start = self.utf16(put.start);
                let most = new.encode_utf16().count();
                self.range8(&(start + s.start.min(most)..start + s.end.min(most)))
            }
            None => put.end..put.end,
        };
        self.reversed = false;
        window.notify_text_input_changed(&self.focus);
        if new.is_empty() {
            // The input method gave up, and what it was to replace is gone.
            cx.emit(InputEvent::Change);
        }
        cx.notify();
    }

    fn bounds_for_range(&mut self, range: Range<usize>, bounds: Bounds<Pixels>, _: &mut Window, _: &mut Context<Self>) -> Option<Bounds<Pixels>> {
        let line = self.line.as_ref()?;
        let range = self.range8(&range);
        Some(Bounds::from_corners(
            point(self.origin.x + line.x_for_index(range.start), bounds.top()),
            point(self.origin.x + line.x_for_index(range.end), bounds.bottom()),
        ))
    }

    fn character_index_for_point(&mut self, at: Point<Pixels>, _: &mut Window, _: &mut Context<Self>) -> Option<usize> {
        Some(self.utf16(self.at_mouse(at)))
    }
}

impl Focusable for Input {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

struct Shaped {
    line: ShapedLine,
    x: Pixels,
}

fn shape(input: &Entity<Input>, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) -> Shaped {
    let muted = look(cx).p.muted;
    let style = window.text_style();
    let this = input.read(cx);
    let (text, color) = if this.text.is_empty() { (this.placeholder.clone(), muted) } else { (this.text.clone(), style.color) };
    let run = |len: usize, marked: bool| TextRun {
        len,
        font: style.font(),
        color,
        background_color: None,
        underline: marked.then_some(UnderlineStyle { color: Some(color), thickness: px(1.), wavy: false }),
        strikethrough: None,
    };
    let runs: Vec<TextRun> = match &this.marked {
        Some(m) => [run(m.start, false), run(m.len(), true), run(text.len() - m.end, false)].into_iter().filter(|r| r.len > 0).collect(),
        None => vec![run(text.len(), false)],
    };
    let line = window.text_system().shape_line(text, style.font_size.to_pixels(window.rem_size()), &runs, None);
    let room = bounds.size.width - px(2.);
    let cursor = line.x_for_index(this.cursor());
    // Keeps the cursor in view when the text is longer than the field.
    let scroll = this.scroll.clamp((cursor - room).max(px(0.)), cursor.max(px(0.))).min((line.width() - room).max(px(0.)));
    let slack = if this.align == TextAlign::Right { (room - line.width()).max(px(0.)) } else { px(0.) };
    let x = bounds.left() - scroll + slack;
    input.update(cx, |this, _| {
        this.scroll = scroll;
        this.origin = point(x, bounds.top());
        this.line = Some(line.clone());
    });
    Shaped { line, x }
}

fn draw(input: &Entity<Input>, bounds: Bounds<Pixels>, shaped: Shaped, window: &mut Window, cx: &mut App) {
    let focus = input.read(cx).focus.clone();
    window.handle_input(&focus, ElementInputHandler::new(bounds, input.clone()), cx);
    let Shaped { line, x } = shaped;
    let p = look(cx).p;
    let this = input.read(cx);
    let (selected, cursor) = (this.selected.clone(), this.cursor());
    let height = window.line_height();
    let top = bounds.top() + (bounds.size.height - height) / 2.;
    if focus.is_focused(window) {
        if selected.is_empty() {
            window.paint_quad(fill(Bounds::new(point(x + line.x_for_index(cursor), top + height * 0.12), size(px(1.5), height * 0.76)), p.ink));
        } else {
            let (from, to) = (line.x_for_index(selected.start), line.x_for_index(selected.end));
            window.paint_quad(fill(Bounds::new(point(x + from, top), size(to - from, height)), p.accent.opacity(0.35)));
        }
    }
    if let Err(e) = line.paint(point(x, top), height, TextAlign::Left, None, window, cx) {
        eprintln!("text: {e}");
    }
}

impl Render for Input {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (layout, paint) = (cx.entity(), cx.entity());
        div()
            .key_context(CONTEXT)
            .track_focus(&self.focus)
            .cursor(CursorStyle::IBeam)
            .w_full()
            .overflow_hidden()
            .on_action(cx.listener(|this, _: &Backspace, window, cx| this.remove(this.before(this.cursor()), window, cx)))
            .on_action(cx.listener(|this, _: &Delete, window, cx| this.remove(this.after(this.cursor()), window, cx)))
            .on_action(cx.listener(|this, _: &Left, window, cx| {
                let to = if this.selected.is_empty() { this.before(this.cursor()) } else { this.selected.start };
                this.move_to(to, window, cx);
            }))
            .on_action(cx.listener(|this, _: &Right, window, cx| {
                let to = if this.selected.is_empty() { this.after(this.cursor()) } else { this.selected.end };
                this.move_to(to, window, cx);
            }))
            .on_action(cx.listener(|this, _: &SelectLeft, window, cx| this.select_to(this.before(this.cursor()), window, cx)))
            .on_action(cx.listener(|this, _: &SelectRight, window, cx| this.select_to(this.after(this.cursor()), window, cx)))
            .on_action(cx.listener(|this, _: &Home, window, cx| this.move_to(0, window, cx)))
            .on_action(cx.listener(|this, _: &End, window, cx| this.move_to(this.text.len(), window, cx)))
            .on_action(cx.listener(|this, _: &SelectHome, window, cx| this.select_to(0, window, cx)))
            .on_action(cx.listener(|this, _: &SelectEnd, window, cx| this.select_to(this.text.len(), window, cx)))
            .on_action(cx.listener(|this, _: &SelectAll, window, cx| {
                this.move_to(0, window, cx);
                this.select_to(this.text.len(), window, cx);
            }))
            .on_action(cx.listener(|this, _: &Copy, _, cx| this.copy(cx)))
            .on_action(cx.listener(|this, _: &Cut, window, cx| {
                this.copy(cx);
                if !this.selected.is_empty() {
                    this.replace_text_in_range(None, "", window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &Paste, window, cx| {
                if let Some(text) = cx.read_from_clipboard().and_then(|i| i.text()) {
                    this.replace_text_in_range(None, &text, window, cx);
                }
            }))
            .on_action(cx.listener(|_, _: &Submit, _, cx| cx.emit(InputEvent::Submit)))
            .on_action(|_: &Leave, window, cx| window.blur(cx))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::mouse_down))
            .on_mouse_up(MouseButton::Left, cx.listener(|this, _: &MouseUpEvent, _, _| this.selecting = false))
            .on_mouse_up_out(MouseButton::Left, cx.listener(|this, _: &MouseUpEvent, _, _| this.selecting = false))
            .on_mouse_move(cx.listener(|this, e: &MouseMoveEvent, window, cx| {
                if this.selecting {
                    this.select_to(this.at_mouse(e.position), window, cx);
                }
            }))
            .child(canvas(move |bounds, window, cx| shape(&layout, bounds, window, cx), move |bounds, shaped, window, cx| draw(&paint, bounds, shaped, window, cx)).w_full().h(window.line_height()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::TestAppContext;

    #[gpui::test]
    fn an_input_method_writes_japanese(cx: &mut TestAppContext) {
        let cx = cx.add_empty_window();
        let input = cx.new_window_entity(|window, cx| Input::new("a🎹b", "", window, cx).limit(5));
        cx.update_window_entity(&input, |input, window, cx| {
            // Between the emoji and the b. Positions are in UTF-16, where the emoji takes two.
            input.set_selected_text_range(3..3, window, cx);
            input.replace_and_mark_text_in_range(None, "に", Some(1..1), window, cx);
            input.replace_and_mark_text_in_range(None, "にほん", Some(1..3), window, cx);
            assert_eq!((input.text().as_ref(), input.marked_text_range(window, cx)), ("a🎹にほんb", Some(3..6)));
            assert_eq!(input.selected_text_range(false, window, cx).unwrap().range, 4..6);

            input.replace_text_in_range(None, "日本", window, cx);
            assert_eq!((input.text().as_ref(), input.marked_text_range(window, cx)), ("a🎹日本b", None));
            assert_eq!(input.selected_text_range(false, window, cx).unwrap().range, 5..5);

            input.replace_text_in_range(None, "語", window, cx);
            assert_eq!(input.text().as_ref(), "a🎹日本語", "keeps to the limit");
            let to = input.before(input.cursor());
            input.remove(to, window, cx);
            let to = input.before("a🎹".len());
            input.move_to("a🎹".len(), window, cx);
            input.remove(to, window, cx);
            assert_eq!(input.text().as_ref(), "a日本", "an emoji goes as one");
        });
    }
}
