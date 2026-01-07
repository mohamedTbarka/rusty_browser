use std::collections::HashMap;

use crate::parser::{parse_inline_style, Element, Node, StyleSheet};
use super::computed::{
    Color, ComputedStyle, Dimension, Display, Edges, FontWeight, TextAlign, parse_length,
};

/// A styled node combining DOM node with computed styles
#[derive(Debug, Clone)]
pub struct StyledNode {
    pub node: Node,
    pub style: ComputedStyle,
    pub children: Vec<StyledNode>,
}

/// Apply styles to a DOM tree, returning a styled tree
pub fn style_tree(node: &Node, stylesheet: &StyleSheet, parent_style: Option<&ComputedStyle>) -> StyledNode {
    match node {
        Node::Document(doc) => {
            let style = ComputedStyle::default();
            let children = doc
                .children
                .iter()
                .map(|child| style_tree(child, stylesheet, Some(&style)))
                .collect();
            StyledNode {
                node: node.clone(),
                style,
                children,
            }
        }
        Node::Element(elem) => {
            let style = compute_style(elem, stylesheet, parent_style);
            let children = elem
                .children
                .iter()
                .map(|child| style_tree(child, stylesheet, Some(&style)))
                .collect();
            StyledNode {
                node: node.clone(),
                style,
                children,
            }
        }
        Node::Text(_) => {
            // Text nodes inherit parent style
            let style = parent_style.cloned().unwrap_or_default();
            StyledNode {
                node: node.clone(),
                style,
                children: Vec::new(),
            }
        }
    }
}

/// Compute the style for an element
fn compute_style(
    element: &Element,
    stylesheet: &StyleSheet,
    parent_style: Option<&ComputedStyle>,
) -> ComputedStyle {
    // Start with default style
    let mut style = default_style_for_tag(&element.tag_name);

    // Inherit certain properties from parent
    if let Some(parent) = parent_style {
        inherit_properties(&mut style, parent);
    }

    // Collect matching rules with their specificity
    let mut matched_rules: Vec<(usize, usize, usize, &HashMap<String, String>)> = Vec::new();

    for rule in &stylesheet.rules {
        for selector in &rule.selectors {
            if selector.matches(element) {
                let specificity = selector.specificity();
                matched_rules.push((specificity.0, specificity.1, specificity.2, &rule.declarations));
            }
        }
    }

    // Sort by specificity (lower specificity first, so higher overwrites)
    matched_rules.sort_by_key(|(a, b, c, _)| (*a, *b, *c));

    // Apply matched rules
    for (_, _, _, declarations) in matched_rules {
        apply_declarations(&mut style, declarations);
    }

    // Apply inline styles (highest specificity)
    if let Some(inline) = element.inline_style() {
        let inline_decls = parse_inline_style(inline);
        apply_declarations(&mut style, &inline_decls);
    }

    style
}

/// Get default style for a tag (user agent stylesheet)
fn default_style_for_tag(tag: &str) -> ComputedStyle {
    let mut style = ComputedStyle::default();

    match tag.to_lowercase().as_str() {
        // Block elements
        "html" | "body" | "div" | "article" | "section" | "nav" | "aside" |
        "header" | "footer" | "main" | "figure" | "figcaption" | "details" | "summary" => {
            style.display = Display::Block;
        }

        // Headings
        "h1" => {
            style.display = Display::Block;
            style.font_size = 32.0;
            style.font_weight = FontWeight::Bold;
            style.margin = Edges { top: 21.0, right: 0.0, bottom: 21.0, left: 0.0 };
        }
        "h2" => {
            style.display = Display::Block;
            style.font_size = 24.0;
            style.font_weight = FontWeight::Bold;
            style.margin = Edges { top: 19.0, right: 0.0, bottom: 19.0, left: 0.0 };
        }
        "h3" => {
            style.display = Display::Block;
            style.font_size = 18.72;
            style.font_weight = FontWeight::Bold;
            style.margin = Edges { top: 18.0, right: 0.0, bottom: 18.0, left: 0.0 };
        }
        "h4" => {
            style.display = Display::Block;
            style.font_size = 16.0;
            style.font_weight = FontWeight::Bold;
            style.margin = Edges { top: 21.0, right: 0.0, bottom: 21.0, left: 0.0 };
        }
        "h5" => {
            style.display = Display::Block;
            style.font_size = 13.28;
            style.font_weight = FontWeight::Bold;
            style.margin = Edges { top: 22.0, right: 0.0, bottom: 22.0, left: 0.0 };
        }
        "h6" => {
            style.display = Display::Block;
            style.font_size = 10.72;
            style.font_weight = FontWeight::Bold;
            style.margin = Edges { top: 24.0, right: 0.0, bottom: 24.0, left: 0.0 };
        }

        // Paragraphs
        "p" => {
            style.display = Display::Block;
            style.margin = Edges { top: 16.0, right: 0.0, bottom: 16.0, left: 0.0 };
        }

        // Lists
        "ul" | "ol" => {
            style.display = Display::Block;
            style.margin = Edges { top: 16.0, right: 0.0, bottom: 16.0, left: 0.0 };
            style.padding = Edges { top: 0.0, right: 0.0, bottom: 0.0, left: 40.0 };
        }
        "li" => {
            style.display = Display::Block;
        }

        // Preformatted
        "pre" => {
            style.display = Display::Block;
            style.margin = Edges { top: 16.0, right: 0.0, bottom: 16.0, left: 0.0 };
        }

        // Inline elements
        "a" => {
            style.color = Color::rgb(0, 0, 238);
        }
        "strong" | "b" => {
            style.font_weight = FontWeight::Bold;
        }
        "em" | "i" => {
            // Italic would be handled here
        }

        // Hidden elements
        "head" | "script" | "style" | "meta" | "link" | "title" => {
            style.display = Display::None;
        }

        // Block quotes
        "blockquote" => {
            style.display = Display::Block;
            style.margin = Edges { top: 16.0, right: 40.0, bottom: 16.0, left: 40.0 };
        }

        // Horizontal rule
        "hr" => {
            style.display = Display::Block;
            style.margin = Edges { top: 8.0, right: 0.0, bottom: 8.0, left: 0.0 };
            style.border_width = Edges { top: 1.0, right: 0.0, bottom: 0.0, left: 0.0 };
            style.border_color = Color::rgb(128, 128, 128);
        }

        _ => {}
    }

    style
}

/// Inherit properties that should cascade from parent
fn inherit_properties(style: &mut ComputedStyle, parent: &ComputedStyle) {
    // Color is inherited
    style.color = parent.color;

    // Font properties are inherited
    style.font_size = parent.font_size;
    style.font_weight = parent.font_weight;
    style.line_height = parent.line_height;

    // Text properties are inherited
    style.text_align = parent.text_align;
}

/// Apply CSS declarations to a computed style
fn apply_declarations(style: &mut ComputedStyle, declarations: &HashMap<String, String>) {
    for (property, value) in declarations {
        apply_property(style, property, value);
    }
}

/// Apply a single CSS property
fn apply_property(style: &mut ComputedStyle, property: &str, value: &str) {
    match property.to_lowercase().as_str() {
        "display" => {
            style.display = Display::parse(value);
        }
        "color" => {
            if let Some(color) = Color::parse(value) {
                style.color = color;
            }
        }
        "background-color" | "background" => {
            // Simplified: only handle solid colors
            if let Some(color) = Color::parse(value) {
                style.background_color = color;
            }
        }
        "font-size" => {
            style.font_size = parse_length(value);
        }
        "font-weight" => {
            style.font_weight = FontWeight::parse(value);
        }
        "line-height" => {
            if let Ok(lh) = value.parse::<f32>() {
                style.line_height = lh;
            }
        }
        "text-align" => {
            style.text_align = TextAlign::parse(value);
        }
        "width" => {
            style.width = Dimension::parse(value);
        }
        "height" => {
            style.height = Dimension::parse(value);
        }
        "margin" => {
            let len = parse_length(value);
            style.margin = Edges::all(len);
        }
        "margin-top" => {
            style.margin.top = parse_length(value);
        }
        "margin-right" => {
            style.margin.right = parse_length(value);
        }
        "margin-bottom" => {
            style.margin.bottom = parse_length(value);
        }
        "margin-left" => {
            style.margin.left = parse_length(value);
        }
        "padding" => {
            let len = parse_length(value);
            style.padding = Edges::all(len);
        }
        "padding-top" => {
            style.padding.top = parse_length(value);
        }
        "padding-right" => {
            style.padding.right = parse_length(value);
        }
        "padding-bottom" => {
            style.padding.bottom = parse_length(value);
        }
        "padding-left" => {
            style.padding.left = parse_length(value);
        }
        "border-width" => {
            let len = parse_length(value);
            style.border_width = Edges::all(len);
        }
        "border-color" => {
            if let Some(color) = Color::parse(value) {
                style.border_color = color;
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::parse_html;

    #[test]
    fn test_style_tree() {
        let html = r#"
            <html>
                <body>
                    <h1>Title</h1>
                    <p>Paragraph</p>
                </body>
            </html>
        "#;

        let doc = parse_html(html);
        let stylesheet = StyleSheet::new();
        let styled = style_tree(&Node::Document(doc), &stylesheet, None);

        // Check that styles were applied
        assert!(!styled.children.is_empty());
    }
}
