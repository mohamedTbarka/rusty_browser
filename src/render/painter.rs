use iced::widget::canvas::{Frame, Path, Stroke, Text};
use iced::{Color as IcedColor, Point, Size};

use crate::layout::{LayoutBox, Rect};
use crate::style::Color;

/// Paint a layout box and its children to a frame
pub fn paint_layout_box(frame: &mut Frame, layout_box: &LayoutBox, scroll_offset: f32) {
    // Paint this box
    paint_box(frame, layout_box, scroll_offset);

    // Paint children
    for child in &layout_box.children {
        paint_layout_box(frame, child, scroll_offset);
    }
}

/// Paint a single box (background, border, text)
fn paint_box(frame: &mut Frame, layout_box: &LayoutBox, scroll_offset: f32) {
    let dims = &layout_box.dimensions;
    let style = &layout_box.style;

    // Get the border box for painting
    let border_box = dims.border_box();

    // Adjust for scroll
    let y = border_box.y - scroll_offset;

    // Skip if off-screen
    if y + border_box.height < 0.0 || y > frame.height() {
        return;
    }

    // Paint background
    if style.background_color.a > 0.0 {
        let bg_color = style.background_color.to_iced_color();
        let bg_rect = Path::rectangle(
            Point::new(border_box.x, y),
            Size::new(border_box.width, border_box.height),
        );
        frame.fill(&bg_rect, bg_color);
    }

    // Paint borders
    paint_borders(frame, layout_box, scroll_offset);

    // Paint text
    if let Some(ref text_content) = layout_box.text {
        paint_text(frame, layout_box, text_content, scroll_offset);
    }
}

/// Paint box borders
fn paint_borders(frame: &mut Frame, layout_box: &LayoutBox, scroll_offset: f32) {
    let dims = &layout_box.dimensions;
    let style = &layout_box.style;
    let border_box = dims.border_box();
    let y = border_box.y - scroll_offset;

    let border_color = style.border_color.to_iced_color();

    // Top border
    if dims.border.top > 0.0 {
        let top_border = Path::line(
            Point::new(border_box.x, y),
            Point::new(border_box.x + border_box.width, y),
        );
        frame.stroke(
            &top_border,
            Stroke::default()
                .with_width(dims.border.top)
                .with_color(border_color),
        );
    }

    // Right border
    if dims.border.right > 0.0 {
        let right_border = Path::line(
            Point::new(border_box.x + border_box.width, y),
            Point::new(border_box.x + border_box.width, y + border_box.height),
        );
        frame.stroke(
            &right_border,
            Stroke::default()
                .with_width(dims.border.right)
                .with_color(border_color),
        );
    }

    // Bottom border
    if dims.border.bottom > 0.0 {
        let bottom_border = Path::line(
            Point::new(border_box.x, y + border_box.height),
            Point::new(border_box.x + border_box.width, y + border_box.height),
        );
        frame.stroke(
            &bottom_border,
            Stroke::default()
                .with_width(dims.border.bottom)
                .with_color(border_color),
        );
    }

    // Left border
    if dims.border.left > 0.0 {
        let left_border = Path::line(
            Point::new(border_box.x, y),
            Point::new(border_box.x, y + border_box.height),
        );
        frame.stroke(
            &left_border,
            Stroke::default()
                .with_width(dims.border.left)
                .with_color(border_color),
        );
    }
}

/// Paint text content
fn paint_text(frame: &mut Frame, layout_box: &LayoutBox, text_content: &str, scroll_offset: f32) {
    let dims = &layout_box.dimensions;
    let style = &layout_box.style;
    let content = &dims.content;

    let y = content.y - scroll_offset;

    // Skip if off-screen
    if y + content.height < 0.0 || y > frame.height() {
        return;
    }

    let text = Text {
        content: text_content.to_string(),
        position: Point::new(content.x, y),
        color: style.color.to_iced_color(),
        size: iced::Pixels(style.font_size),
        ..Text::default()
    };

    frame.fill_text(text);
}

/// Render a simple display list item
#[derive(Debug, Clone)]
pub enum DisplayCommand {
    SolidColor(Color, Rect),
    Text(String, Color, f32, f32, f32), // text, color, x, y, size
}

/// Build a display list from a layout tree
pub fn build_display_list(layout_box: &LayoutBox) -> Vec<DisplayCommand> {
    let mut commands = Vec::new();
    render_layout_box(&mut commands, layout_box);
    commands
}

fn render_layout_box(commands: &mut Vec<DisplayCommand>, layout_box: &LayoutBox) {
    render_background(commands, layout_box);
    render_borders(commands, layout_box);
    render_text(commands, layout_box);

    for child in &layout_box.children {
        render_layout_box(commands, child);
    }
}

fn render_background(commands: &mut Vec<DisplayCommand>, layout_box: &LayoutBox) {
    let style = &layout_box.style;
    if style.background_color.a > 0.0 {
        commands.push(DisplayCommand::SolidColor(
            style.background_color,
            layout_box.dimensions.border_box(),
        ));
    }
}

fn render_borders(commands: &mut Vec<DisplayCommand>, layout_box: &LayoutBox) {
    let dims = &layout_box.dimensions;
    let style = &layout_box.style;
    let border_box = dims.border_box();
    let color = style.border_color;

    // Top border
    if dims.border.top > 0.0 {
        commands.push(DisplayCommand::SolidColor(
            color,
            Rect::new(border_box.x, border_box.y, border_box.width, dims.border.top),
        ));
    }

    // Bottom border
    if dims.border.bottom > 0.0 {
        commands.push(DisplayCommand::SolidColor(
            color,
            Rect::new(
                border_box.x,
                border_box.y + border_box.height - dims.border.bottom,
                border_box.width,
                dims.border.bottom,
            ),
        ));
    }

    // Left border
    if dims.border.left > 0.0 {
        commands.push(DisplayCommand::SolidColor(
            color,
            Rect::new(border_box.x, border_box.y, dims.border.left, border_box.height),
        ));
    }

    // Right border
    if dims.border.right > 0.0 {
        commands.push(DisplayCommand::SolidColor(
            color,
            Rect::new(
                border_box.x + border_box.width - dims.border.right,
                border_box.y,
                dims.border.right,
                border_box.height,
            ),
        ));
    }
}

fn render_text(commands: &mut Vec<DisplayCommand>, layout_box: &LayoutBox) {
    if let Some(ref text) = layout_box.text {
        let style = &layout_box.style;
        let content = &layout_box.dimensions.content;
        commands.push(DisplayCommand::Text(
            text.clone(),
            style.color,
            content.x,
            content.y,
            style.font_size,
        ));
    }
}
