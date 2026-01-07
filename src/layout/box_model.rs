use crate::parser::Node;
use crate::style::{ComputedStyle, Display};

/// A rectangle with position and dimensions
#[derive(Debug, Clone, Copy, Default)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl Rect {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self { x, y, width, height }
    }

    pub fn zero() -> Self {
        Self::default()
    }

    pub fn right(&self) -> f32 {
        self.x + self.width
    }

    pub fn bottom(&self) -> f32 {
        self.y + self.height
    }

    pub fn contains(&self, px: f32, py: f32) -> bool {
        px >= self.x && px <= self.right() && py >= self.y && py <= self.bottom()
    }
}

/// The CSS box model dimensions
#[derive(Debug, Clone, Copy, Default)]
pub struct Dimensions {
    /// Position and size of content area
    pub content: Rect,
    /// Padding around content
    pub padding: EdgeSizes,
    /// Border around padding
    pub border: EdgeSizes,
    /// Margin around border
    pub margin: EdgeSizes,
}

/// Edge sizes for margin, padding, border
#[derive(Debug, Clone, Copy, Default)]
pub struct EdgeSizes {
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub left: f32,
}

impl EdgeSizes {
    pub fn zero() -> Self {
        Self::default()
    }
}

impl Dimensions {
    pub fn zero() -> Self {
        Self::default()
    }

    /// Total width including margin, border, padding
    pub fn margin_box_width(&self) -> f32 {
        self.content.width
            + self.padding.left
            + self.padding.right
            + self.border.left
            + self.border.right
            + self.margin.left
            + self.margin.right
    }

    /// Total height including margin, border, padding
    pub fn margin_box_height(&self) -> f32 {
        self.content.height
            + self.padding.top
            + self.padding.bottom
            + self.border.top
            + self.border.bottom
            + self.margin.top
            + self.margin.bottom
    }

    /// The padding box (content + padding)
    pub fn padding_box(&self) -> Rect {
        Rect {
            x: self.content.x - self.padding.left,
            y: self.content.y - self.padding.top,
            width: self.content.width + self.padding.left + self.padding.right,
            height: self.content.height + self.padding.top + self.padding.bottom,
        }
    }

    /// The border box (content + padding + border)
    pub fn border_box(&self) -> Rect {
        let padding = self.padding_box();
        Rect {
            x: padding.x - self.border.left,
            y: padding.y - self.border.top,
            width: padding.width + self.border.left + self.border.right,
            height: padding.height + self.border.top + self.border.bottom,
        }
    }

    /// The margin box (content + padding + border + margin)
    pub fn margin_box(&self) -> Rect {
        let border = self.border_box();
        Rect {
            x: border.x - self.margin.left,
            y: border.y - self.margin.top,
            width: border.width + self.margin.left + self.margin.right,
            height: border.height + self.margin.top + self.margin.bottom,
        }
    }
}

/// Type of layout box
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BoxType {
    /// Block-level box (block, flex, grid)
    Block,
    /// Inline-level box
    Inline,
    /// Anonymous block box (for text and inline content)
    Anonymous,
}

/// A node in the layout tree
#[derive(Debug, Clone)]
pub struct LayoutBox {
    /// The box type
    pub box_type: BoxType,
    /// Dimensions of this box
    pub dimensions: Dimensions,
    /// Computed style for this box
    pub style: ComputedStyle,
    /// Child layout boxes
    pub children: Vec<LayoutBox>,
    /// Reference to DOM node (if any)
    pub node: Option<Node>,
    /// Text content (for text nodes)
    pub text: Option<String>,
}

impl LayoutBox {
    pub fn new(box_type: BoxType, style: ComputedStyle) -> Self {
        Self {
            box_type,
            dimensions: Dimensions::zero(),
            style,
            children: Vec::new(),
            node: None,
            text: None,
        }
    }

    pub fn new_anonymous() -> Self {
        Self::new(BoxType::Anonymous, ComputedStyle::default())
    }

    /// Check if this is a block box
    pub fn is_block(&self) -> bool {
        self.box_type == BoxType::Block
    }

    /// Check if this is an inline box
    pub fn is_inline(&self) -> bool {
        self.box_type == BoxType::Inline || self.box_type == BoxType::Anonymous
    }

    /// Get the box type for a display value
    pub fn box_type_for_display(display: Display) -> BoxType {
        match display {
            Display::Block => BoxType::Block,
            Display::Inline | Display::InlineBlock => BoxType::Inline,
            Display::None => BoxType::Inline, // Won't be rendered anyway
        }
    }

    /// Get or create an inline container for inline children
    pub fn get_inline_container(&mut self) -> &mut LayoutBox {
        match self.box_type {
            BoxType::Inline | BoxType::Anonymous => self,
            BoxType::Block => {
                // If the last child is an anonymous block, use it
                // Otherwise, create a new anonymous block
                let needs_new = match self.children.last() {
                    Some(child) => child.box_type != BoxType::Anonymous,
                    None => true,
                };

                if needs_new {
                    self.children.push(LayoutBox::new_anonymous());
                }

                self.children.last_mut().unwrap()
            }
        }
    }
}
