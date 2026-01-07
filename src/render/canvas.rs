use iced::mouse;
use iced::widget::canvas::{self, Cache, Canvas, Geometry};
use iced::{Element, Length, Rectangle, Renderer, Theme};

use crate::layout::LayoutBox;
use super::painter::paint_layout_box;

/// Message for browser canvas interactions
#[derive(Debug, Clone)]
pub enum CanvasMessage {
    Scrolled(f32),
    Clicked(f32, f32),
}

/// State for the browser canvas
pub struct BrowserCanvas {
    cache: Cache,
    layout: Option<LayoutBox>,
    scroll_offset: f32,
    content_height: f32,
}

impl BrowserCanvas {
    pub fn new() -> Self {
        Self {
            cache: Cache::new(),
            layout: None,
            scroll_offset: 0.0,
            content_height: 0.0,
        }
    }

    pub fn set_layout(&mut self, layout: LayoutBox, content_height: f32) {
        self.layout = Some(layout);
        self.content_height = content_height;
        self.scroll_offset = 0.0;
        self.cache.clear();
    }

    pub fn scroll(&mut self, delta: f32, viewport_height: f32) {
        let max_scroll = (self.content_height - viewport_height).max(0.0);
        self.scroll_offset = (self.scroll_offset + delta).clamp(0.0, max_scroll);
        self.cache.clear();
    }

    pub fn clear(&mut self) {
        self.layout = None;
        self.scroll_offset = 0.0;
        self.content_height = 0.0;
        self.cache.clear();
    }

    pub fn view(&self) -> Element<'_, CanvasMessage> {
        Canvas::new(self)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }
}

impl Default for BrowserCanvas {
    fn default() -> Self {
        Self::new()
    }
}

impl canvas::Program<CanvasMessage> for &BrowserCanvas {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let geometry = self.cache.draw(renderer, bounds.size(), |frame| {
            // Clear with white background
            use iced::widget::canvas::Path;
            use iced::{Color, Point, Size};

            let background = Path::rectangle(Point::ORIGIN, frame.size());
            frame.fill(&background, Color::WHITE);

            // Draw the layout tree
            if let Some(ref layout) = self.layout {
                paint_layout_box(frame, layout, self.scroll_offset);
            }
        });

        vec![geometry]
    }

    fn update(
        &self,
        _state: &mut Self::State,
        event: canvas::Event,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> (canvas::event::Status, Option<CanvasMessage>) {
        match event {
            canvas::Event::Mouse(mouse::Event::WheelScrolled { delta }) => {
                let scroll_delta = match delta {
                    mouse::ScrollDelta::Lines { y, .. } => -y * 20.0,
                    mouse::ScrollDelta::Pixels { y, .. } => -y,
                };
                (
                    canvas::event::Status::Captured,
                    Some(CanvasMessage::Scrolled(scroll_delta)),
                )
            }
            canvas::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                if let mouse::Cursor::Available(position) = _cursor {
                    let relative_x = position.x - bounds.x;
                    let relative_y = position.y - bounds.y + self.scroll_offset;
                    (
                        canvas::event::Status::Captured,
                        Some(CanvasMessage::Clicked(relative_x, relative_y)),
                    )
                } else {
                    (canvas::event::Status::Ignored, None)
                }
            }
            _ => (canvas::event::Status::Ignored, None),
        }
    }
}
