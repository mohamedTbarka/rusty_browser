use crate::parser::Node;
use crate::style::{Display, StyledNode};

use super::box_model::{BoxType, Dimensions, EdgeSizes, LayoutBox, Rect};

/// Build a layout tree from a styled tree
pub fn build_layout_tree(styled_node: &StyledNode) -> LayoutBox {
    let box_type = LayoutBox::box_type_for_display(styled_node.style.display);
    let mut layout_box = LayoutBox::new(box_type, styled_node.style.clone());
    layout_box.node = Some(styled_node.node.clone());

    // Handle text nodes
    if let Node::Text(text) = &styled_node.node {
        layout_box.text = Some(text.clone());
        layout_box.box_type = BoxType::Inline;
        return layout_box;
    }

    // Skip display: none elements
    if styled_node.style.display == Display::None {
        return layout_box;
    }

    // Process children
    for child in &styled_node.children {
        // Skip display: none children
        if child.style.display == Display::None {
            continue;
        }

        let child_box = build_layout_tree(child);

        match child_box.box_type {
            BoxType::Block => {
                layout_box.children.push(child_box);
            }
            BoxType::Inline | BoxType::Anonymous => {
                // Get or create an inline container
                layout_box.get_inline_container().children.push(child_box);
            }
        }
    }

    layout_box
}

/// Perform layout calculation on the tree
pub fn layout(layout_box: &mut LayoutBox, containing_block: Dimensions) {
    match layout_box.box_type {
        BoxType::Block => layout_block(layout_box, containing_block),
        BoxType::Inline | BoxType::Anonymous => layout_inline(layout_box, containing_block),
    }
}

/// Layout a block-level box
fn layout_block(layout_box: &mut LayoutBox, containing_block: Dimensions) {
    // Calculate width first (depends on containing block)
    calculate_block_width(layout_box, containing_block);

    // Calculate position
    calculate_block_position(layout_box, containing_block);

    // Layout children
    layout_children(layout_box);

    // Calculate height (depends on children)
    calculate_block_height(layout_box);
}

/// Calculate the width of a block box
fn calculate_block_width(layout_box: &mut LayoutBox, containing_block: Dimensions) {
    let style = &layout_box.style;
    let d = &mut layout_box.dimensions;

    // Set margin, padding, border from style
    d.margin = EdgeSizes {
        top: style.margin.top,
        right: style.margin.right,
        bottom: style.margin.bottom,
        left: style.margin.left,
    };
    d.padding = EdgeSizes {
        top: style.padding.top,
        right: style.padding.right,
        bottom: style.padding.bottom,
        left: style.padding.left,
    };
    d.border = EdgeSizes {
        top: style.border_width.top,
        right: style.border_width.right,
        bottom: style.border_width.bottom,
        left: style.border_width.left,
    };

    // Calculate width
    let total_padding = d.padding.left + d.padding.right;
    let total_border = d.border.left + d.border.right;
    let total_margin = d.margin.left + d.margin.right;

    // If width is specified, use it
    let content_width = style
        .width
        .resolve(containing_block.content.width)
        .unwrap_or_else(|| {
            // Auto width: fill available space
            containing_block.content.width - total_padding - total_border - total_margin
        });

    d.content.width = content_width.max(0.0);
}

/// Calculate the position of a block box
fn calculate_block_position(layout_box: &mut LayoutBox, containing_block: Dimensions) {
    let d = &mut layout_box.dimensions;

    // Position relative to containing block
    d.content.x = containing_block.content.x + d.margin.left + d.border.left + d.padding.left;

    // Vertical position is accumulated as we layout siblings
    // This is set by the parent during layout_children
    d.content.y = containing_block.content.y
        + containing_block.content.height
        + d.margin.top
        + d.border.top
        + d.padding.top;
}

/// Layout children of a box
fn layout_children(layout_box: &mut LayoutBox) {
    let mut child_y = layout_box.dimensions.content.y;

    for child in &mut layout_box.children {
        // Create containing block for child
        let mut containing_block = layout_box.dimensions;
        containing_block.content.y = child_y;
        containing_block.content.height = 0.0;

        layout(child, containing_block);

        // Move down for next child
        child_y += child.dimensions.margin_box_height();
    }
}

/// Calculate the height of a block box
fn calculate_block_height(layout_box: &mut LayoutBox) {
    let style = &layout_box.style;

    // If height is specified, use it
    if let Some(height) = style.height.resolve(0.0) {
        layout_box.dimensions.content.height = height;
        return;
    }

    // Otherwise, height is sum of children heights
    let children_height: f32 = layout_box
        .children
        .iter()
        .map(|child| child.dimensions.margin_box_height())
        .sum();

    layout_box.dimensions.content.height = children_height;
}

/// Layout inline content
fn layout_inline(layout_box: &mut LayoutBox, containing_block: Dimensions) {
    let d = &mut layout_box.dimensions;
    let style = &layout_box.style;

    // Set box properties from style
    d.margin = EdgeSizes {
        top: 0.0, // Inline elements don't have vertical margin
        right: style.margin.right,
        bottom: 0.0,
        left: style.margin.left,
    };
    d.padding = EdgeSizes {
        top: style.padding.top,
        right: style.padding.right,
        bottom: style.padding.bottom,
        left: style.padding.left,
    };
    d.border = EdgeSizes {
        top: style.border_width.top,
        right: style.border_width.right,
        bottom: style.border_width.bottom,
        left: style.border_width.left,
    };

    // For text nodes, calculate size based on text
    if let Some(ref text) = layout_box.text {
        // Simplified text measurement
        // In a real browser, we'd use actual font metrics
        let char_width = style.font_size * 0.6; // Approximate
        let text_width = text.len() as f32 * char_width;
        let line_height = style.font_size * style.line_height;

        d.content.width = text_width.min(containing_block.content.width);
        d.content.height = line_height;
    } else {
        // Anonymous box - layout children
        let mut x = 0.0;
        let mut max_height: f32 = 0.0;

        for child in &mut layout_box.children {
            let mut child_containing = containing_block;
            child_containing.content.width = containing_block.content.width - x;

            layout(child, child_containing);

            child.dimensions.content.x = containing_block.content.x + x;
            child.dimensions.content.y = containing_block.content.y;

            x += child.dimensions.margin_box_width();
            max_height = max_height.max(child.dimensions.margin_box_height());
        }

        d.content.width = x;
        d.content.height = max_height;
    }

    d.content.x = containing_block.content.x;
    d.content.y = containing_block.content.y;
}

/// Get the total height of the layout tree
pub fn get_tree_height(layout_box: &LayoutBox) -> f32 {
    let own_height = layout_box.dimensions.margin_box_height();
    let children_height: f32 = layout_box
        .children
        .iter()
        .map(get_tree_height)
        .sum();

    own_height.max(children_height)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::parse_html;
    use crate::parser::StyleSheet;
    use crate::style::style_tree;

    #[test]
    fn test_layout_simple() {
        let html = "<html><body><p>Hello</p></body></html>";
        let doc = parse_html(html);
        let stylesheet = StyleSheet::new();
        let styled = style_tree(&crate::parser::Node::Document(doc), &stylesheet, None);
        let mut layout = build_layout_tree(&styled);

        let containing = Dimensions {
            content: Rect::new(0.0, 0.0, 800.0, 600.0),
            ..Default::default()
        };

        super::layout(&mut layout, containing);

        // Check that layout was performed
        assert!(layout.dimensions.content.width > 0.0);
    }
}
