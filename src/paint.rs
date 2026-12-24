//! Colours, coloured text and boxes. Everything the screens share.
//!
//! Texts in `content/` carry small marks: `code`, «gold», ‹faded›, ⟦red⟧ and ⟨green⟩.
//! `marked` turns those into coloured pieces, and `wrap` breaks long lines between words.

use crate::tokens::{self, Kind};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Clear, Paragraph, Widget},
};

pub const NIGHT: Color = Color::Rgb(16, 12, 22);
pub const PANEL: Color = Color::Rgb(24, 19, 32);
pub const RAISED: Color = Color::Rgb(40, 32, 52);
pub const EDGE: Color = Color::Rgb(78, 66, 98);
pub const TEXT: Color = Color::Rgb(226, 219, 210);
pub const SOFT: Color = Color::Rgb(150, 139, 160);
pub const FAINT: Color = Color::Rgb(96, 85, 110);
pub const GOLD: Color = Color::Rgb(248, 200, 96);
pub const EMBER: Color = Color::Rgb(242, 138, 62);
pub const RED: Color = Color::Rgb(238, 98, 92);
pub const GREEN: Color = Color::Rgb(130, 214, 112);
pub const BLUE: Color = Color::Rgb(116, 170, 250);
pub const CYAN: Color = Color::Rgb(124, 222, 220);
pub const PURPLE: Color = Color::Rgb(188, 138, 236);

pub fn fg(color: Color) -> Style {
    Style::new().fg(color)
}

pub fn bold(color: Color) -> Style {
    fg(color).add_modifier(Modifier::BOLD)
}

fn style_of(kind: Kind) -> Style {
    fg(match kind {
        Kind::Keyword => PURPLE,
        Kind::Type => CYAN,
        Kind::Function => BLUE,
        Kind::Macro => BLUE,
        Kind::Number => EMBER,
        Kind::Text => GREEN,
        Kind::Lifetime => GOLD,
        Kind::Comment => FAINT,
        Kind::Sign => SOFT,
        Kind::Name | Kind::Space => TEXT,
    })
}

/// Colours a whole piece of code, line by line.
pub fn code(src: &str) -> Vec<Line<'static>> {
    let mut lines = vec![Vec::new()];
    for token in tokens::tokenize(src) {
        let style = style_of(token.kind);
        // One token can cover several lines (spaces, a long comment), so cut it at the line ends.
        for (i, part) in src[token.start..token.end].split('\n').enumerate() {
            if i > 0 {
                lines.push(Vec::new());
            }
            if !part.is_empty() {
                lines.last_mut().expect("never empty").push(Span::styled(part.to_string(), style));
            }
        }
    }
    lines.into_iter().map(Line::from).collect()
}

/// Turns one line with marks into coloured pieces.
pub fn marked(text: &str, base: Style) -> Vec<Span<'static>> {
    let mut out: Vec<Span> = Vec::new();
    let mut now = String::new();
    let mut style = base;
    let mut in_code = false;
    let flush = |now: &mut String, style: Style, out: &mut Vec<Span<'static>>| {
        if !now.is_empty() {
            out.push(Span::styled(std::mem::take(now), style));
        }
    };
    for c in text.chars() {
        let next = match c {
            '`' => {
                in_code = !in_code;
                Some(if in_code { fg(CYAN) } else { base })
            }
            _ if in_code => None,
            '«' => Some(base.patch(bold(GOLD))),
            '‹' => Some(base.patch(fg(FAINT))),
            '⟦' => Some(base.patch(fg(RED))),
            '⟨' => Some(base.patch(fg(GREEN))),
            '»' | '›' | '⟧' | '⟩' => Some(base),
            _ => None,
        };
        match next {
            Some(new) => {
                flush(&mut now, style, &mut out);
                style = new;
            }
            None => now.push(c),
        }
    }
    flush(&mut now, style, &mut out);
    out
}

/// How many ticks of a film there are in a second, and for how many the last picture stays
/// before it starts again.
const TICKS: f32 = 5.0;
const HOLD: usize = 9;

/// The pictures of a film, and for how many ticks each of them stays. See `films.txt`: a line
/// with `%` or `% 3` ends a picture, and `~` is an empty line. A picture that doesn't move is a
/// film too, with only one picture in it.
fn frames(art: &str) -> Vec<(Vec<Line<'static>>, usize)> {
    let mut out = Vec::new();
    let mut now: Vec<&str> = Vec::new();
    for line in art.trim_matches('\n').lines() {
        match line.strip_prefix('%') {
            Some(ticks) => out.push((std::mem::take(&mut now), ticks.trim().parse().unwrap_or(1))),
            None => now.push(if line == "~" { "" } else { line }),
        }
    }
    if !now.is_empty() || out.is_empty() {
        out.push((now, HOLD));
    }
    out.into_iter().map(|(lines, ticks)| (lines.into_iter().map(|l| Line::from(marked(l, fg(TEXT)))).collect(), ticks)).collect()
}

/// A picture that may move. `age` is how long you've been looking at it, in seconds.
pub fn film(art: &str, age: f32) -> Vec<Line<'static>> {
    let all = frames(art);
    let around: usize = all.iter().map(|(_, ticks)| ticks).sum();
    let mut left = (age * TICKS) as usize % around.max(1);
    for (picture, ticks) in all {
        if left < ticks {
            return picture;
        }
        left -= ticks;
    }
    Vec::new()
}

/// How much room a picture needs, all of its film counted.
pub fn film_size(art: &str) -> (u16, u16) {
    let all = frames(art);
    let wide = all.iter().flat_map(|(lines, _)| lines).map(Line::width).max().unwrap_or(0);
    let high = all.iter().map(|(lines, _)| lines.len()).max().unwrap_or(0);
    (wide as u16, high as u16)
}

/// A text of one or more paragraphs, broken into lines of at most `width` letters.
pub fn wrap(text: &str, width: u16, base: Style) -> Vec<Line<'static>> {
    let mut out = Vec::new();
    for (i, paragraph) in text.trim().split("\n\n").enumerate() {
        if i > 0 {
            out.push(Line::default());
        }
        let one_line = paragraph.lines().map(str::trim).collect::<Vec<_>>().join(" ");
        out.extend(wrap_spans(marked(&one_line, base), width.max(4) as usize));
    }
    out
}

/// Breaks coloured text between words.
pub fn wrap_spans(spans: Vec<Span<'static>>, width: usize) -> Vec<Line<'static>> {
    // First cut everything into words and spaces. A word can change colour halfway: `code`s.
    let mut words: Vec<Vec<Span>> = vec![Vec::new()];
    for span in spans {
        for (i, part) in span.content.split(' ').enumerate() {
            if i > 0 {
                words.push(Vec::new());
            }
            if !part.is_empty() {
                words.last_mut().expect("never empty").push(Span::styled(part.to_string(), span.style));
            }
        }
    }
    let mut lines = Vec::new();
    let mut line: Vec<Span> = Vec::new();
    let mut used = 0;
    for word in words {
        let long: usize = word.iter().map(Span::width).sum();
        if used > 0 && used + 1 + long > width {
            lines.push(Line::from(std::mem::take(&mut line)));
            used = 0;
        }
        if used > 0 {
            // The space takes the colour of the word before it, so underlines don't break.
            let style = if line.last().map(|s| s.style) == word.first().map(|s| s.style) {
                line.last().map_or(Style::new(), |s| s.style)
            } else {
                Style::new()
            };
            line.push(Span::styled(" ", style));
            used += 1;
        }
        used += long;
        line.extend(word);
    }
    lines.push(Line::from(line));
    lines
}

/// The number keys for a question with this many answers: "1 2 3".
pub fn numbers(answers: usize) -> String {
    (1..=answers).map(|n| n.to_string()).collect::<Vec<_>>().join(" ")
}

/// Writes lines into an area and returns how many rows were used.
pub fn write(buf: &mut Buffer, area: Rect, lines: Vec<Line>) -> u16 {
    let rows = (lines.len() as u16).min(area.height);
    for (line, y) in lines.iter().zip(area.y..area.y + rows) {
        buf.set_line(area.x, y, line, area.width);
    }
    rows
}

/// Writes one line in the middle.
pub fn center(buf: &mut Buffer, area: Rect, line: Line) {
    if area.height == 0 {
        return;
    }
    let width = line.width() as u16;
    let x = area.x + area.width.saturating_sub(width) / 2;
    buf.set_line(x, area.y, &line, area.width);
}

pub fn fill(buf: &mut Buffer, area: Rect, color: Color) {
    let area = area.intersection(buf.area);
    for y in area.top()..area.bottom() {
        for x in area.left()..area.right() {
            buf[(x, y)].reset();
            buf[(x, y)].set_bg(color);
        }
    }
}

/// A box with a title. Returns the space inside it.
pub fn panel(buf: &mut Buffer, area: Rect, title: &str, edge: Color) -> Rect {
    let mut block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(fg(edge))
        .style(Style::new().bg(PANEL));
    if !title.is_empty() {
        block = block.title(Line::styled(format!(" {title} "), bold(edge)));
    }
    let inner = block.inner(area);
    Clear.render(area, buf);
    block.render(area, buf);
    inner
}

/// A box in the middle of the screen, on top of everything else.
pub fn popup(buf: &mut Buffer, screen: Rect, width: u16, height: u16, title: &str, edge: Color) -> Rect {
    let width = width.min(screen.width);
    let height = height.min(screen.height);
    let area = Rect::new(
        screen.x + (screen.width - width) / 2,
        screen.y + (screen.height - height) / 2,
        width,
        height,
    );
    // Push what's behind it into the dark, so the eye goes to the box.
    for y in screen.top()..screen.bottom() {
        for x in screen.left()..screen.right() {
            buf[(x, y)].set_style(Style::new().add_modifier(Modifier::DIM));
        }
    }
    panel(buf, area, title, edge)
}

/// The row of keys at the bottom: `[("Enter", "go on"), ...]`.
/// If they don't all fit, there's a … at the end. The test robot never wants to see that.
pub fn keys(buf: &mut Buffer, area: Rect, list: &[(&str, &str)]) {
    fill(buf, area, NIGHT);
    let row = |gap: &str| {
        let mut spans = Vec::new();
        for (key, what) in list {
            spans.push(Span::styled(format!(" {key} "), bold(NIGHT).bg(SOFT)));
            spans.push(Span::styled(format!(" {what}{gap}"), fg(SOFT)));
        }
        Line::from(spans)
    };
    // The gap behind the last key doesn't have to fit.
    let fits = |line: &Line, gap: usize| line.width() <= area.width as usize + gap;
    let (wide, tight) = (row("  "), row(" "));
    let (line, fits) = if fits(&wide, 2) { (wide, true) } else { (tight.clone(), fits(&tight, 1)) };
    Paragraph::new(line).render(area, buf);
    if !fits {
        buf.set_string(area.right() - 1, area.y, "…", fg(SOFT));
    }
}

/// A bar such as a health bar. `part` is from 0.0 to 1.0. It moves in eighths of a cell.
pub fn bar(buf: &mut Buffer, area: Rect, part: f32, color: Color) {
    const EIGHTHS: [&str; 9] = [" ", "▏", "▎", "▍", "▌", "▋", "▊", "▉", "█"];
    let eighths = (part.clamp(0.0, 1.0) * area.width as f32 * 8.0).round() as usize;
    for i in 0..area.width {
        let here = eighths.saturating_sub(i as usize * 8).min(8);
        buf[(area.x + i, area.y)].set_symbol(EIGHTHS[here]).set_fg(color).set_bg(RAISED);
    }
}

/// Fits the colours to terminals that only know 256 of them.
pub fn fewer_colors(buf: &mut Buffer) {
    fn near(c: Color) -> Color {
        let Color::Rgb(r, g, b) = c else { return c };
        // 16 to 231 is a cube with 6 steps per colour, 232 to 255 is a row of greys.
        let step = |v: u8| match v {
            0..48 => 0u8,
            48..115 => 1,
            _ => (v - 35) / 40,
        };
        let level = |s: u8| if s == 0 { 0 } else { 55 + s as i32 * 40 };
        let away = |x: i32, y: i32, z: i32| {
            (x - r as i32).pow(2) + (y - g as i32).pow(2) + (z - b as i32).pow(2)
        };
        let (cr, cg, cb) = (step(r), step(g), step(b));
        let mean = (r as i32 + g as i32 + b as i32) / 3;
        let grey = ((mean - 8) / 10).clamp(0, 23);
        let grey_level = 8 + grey * 10;
        if away(grey_level, grey_level, grey_level) < away(level(cr), level(cg), level(cb)) {
            Color::Indexed(232 + grey as u8)
        } else {
            Color::Indexed(16 + 36 * cr + 6 * cg + cb)
        }
    }
    for cell in &mut buf.content {
        cell.fg = near(cell.fg);
        cell.bg = near(cell.bg);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plain(lines: &[Line]) -> Vec<String> {
        lines.iter().map(|l| l.spans.iter().map(|s| s.content.as_ref()).collect()).collect()
    }

    #[test]
    fn marks_are_gone_and_words_stay_whole() {
        let lines = wrap("one `two` three\nfour\n\nfive", 9, fg(TEXT));
        assert_eq!(plain(&lines), ["one two", "three", "four", "", "five"]);
    }

    #[test]
    fn a_mark_can_touch_a_word() {
        let lines = wrap("say `x`, then «stop».", 80, fg(TEXT));
        assert_eq!(plain(&lines), ["say x, then stop."]);
    }

    #[test]
    fn signs_inside_code_are_not_marks() {
        assert_eq!(plain(&wrap("`a«b`", 80, fg(TEXT))), ["a«b"]);
    }

    #[test]
    fn code_keeps_every_line() {
        assert_eq!(plain(&code("fn a() {\n\n    1\n}")), ["fn a() {", "", "    1", "}"]);
    }

    #[test]
    fn colours_can_be_squeezed() {
        let mut buf = Buffer::empty(Rect::new(0, 0, 1, 1));
        buf[(0, 0)].set_fg(Color::Rgb(255, 0, 0)).set_bg(Color::Rgb(10, 10, 10));
        fewer_colors(&mut buf);
        assert_eq!(buf[(0, 0)].fg, Color::Indexed(196));
        assert_eq!(buf[(0, 0)].bg, Color::Indexed(232));
    }
}
