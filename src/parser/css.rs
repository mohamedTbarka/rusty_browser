use lightningcss::properties::Property;
use lightningcss::rules::CssRule;
use lightningcss::stylesheet::{ParserOptions, StyleSheet as LightningStyleSheet};
use std::collections::HashMap;

use super::dom::{Document, Element, Node};
use super::html::find_elements_by_tag;

/// A parsed stylesheet containing rules
#[derive(Debug, Clone)]
pub struct StyleSheet {
    pub rules: Vec<StyleRule>,
}

/// A single CSS rule with selector and declarations
#[derive(Debug, Clone)]
pub struct StyleRule {
    pub selectors: Vec<Selector>,
    pub declarations: HashMap<String, String>,
}

/// A simplified CSS selector
#[derive(Debug, Clone)]
pub enum Selector {
    /// Universal selector: *
    Universal,
    /// Type selector: div, p, span
    Type(String),
    /// Class selector: .classname
    Class(String),
    /// ID selector: #id
    Id(String),
    /// Compound selector: div.class#id
    Compound(Vec<Selector>),
}

impl Selector {
    /// Check if this selector matches an element
    pub fn matches(&self, element: &Element) -> bool {
        match self {
            Selector::Universal => true,
            Selector::Type(tag) => element.tag_name.eq_ignore_ascii_case(tag),
            Selector::Class(class) => element.has_class(class),
            Selector::Id(id) => element.id() == Some(id.as_str()),
            Selector::Compound(selectors) => selectors.iter().all(|s| s.matches(element)),
        }
    }

    /// Calculate specificity (a, b, c) for this selector
    /// a = ID selectors
    /// b = class selectors
    /// c = type selectors
    pub fn specificity(&self) -> (usize, usize, usize) {
        match self {
            Selector::Universal => (0, 0, 0),
            Selector::Type(_) => (0, 0, 1),
            Selector::Class(_) => (0, 1, 0),
            Selector::Id(_) => (1, 0, 0),
            Selector::Compound(selectors) => {
                let mut a = 0;
                let mut b = 0;
                let mut c = 0;
                for s in selectors {
                    let (sa, sb, sc) = s.specificity();
                    a += sa;
                    b += sb;
                    c += sc;
                }
                (a, b, c)
            }
        }
    }
}

impl StyleSheet {
    pub fn new() -> Self {
        Self { rules: Vec::new() }
    }

    /// Parse CSS text into a stylesheet
    pub fn parse(css: &str) -> Self {
        let mut stylesheet = Self::new();

        // Parse with lightningcss
        let Ok(parsed) = LightningStyleSheet::parse(css, ParserOptions::default()) else {
            return stylesheet;
        };

        // Convert rules
        for rule in &parsed.rules.0 {
            if let CssRule::Style(style_rule) = rule {
                let mut declarations = HashMap::new();

                // Extract declarations
                for (decl, _important) in style_rule.declarations.iter() {
                    let (name, value) = property_to_string(decl);
                    if !name.is_empty() {
                        declarations.insert(name, value);
                    }
                }

                // Parse selectors
                let selectors = parse_selector_list(&style_rule.selectors.to_string());

                if !selectors.is_empty() && !declarations.is_empty() {
                    stylesheet.rules.push(StyleRule {
                        selectors,
                        declarations,
                    });
                }
            }
        }

        stylesheet
    }

    /// Merge another stylesheet into this one
    pub fn merge(&mut self, other: StyleSheet) {
        self.rules.extend(other.rules);
    }
}

impl Default for StyleSheet {
    fn default() -> Self {
        Self::new()
    }
}

/// Convert a lightningcss Property to name/value strings
fn property_to_string(property: &Property) -> (String, String) {
    // Get the property name and a simplified value representation
    let css_string = format!("{:?}", property);

    // Extract property name from the enum variant
    let name = match property {
        Property::Color(_) => "color",
        Property::BackgroundColor(_) => "background-color",
        Property::Display(_) => "display",
        Property::Width(_) => "width",
        Property::Height(_) => "height",
        Property::MarginTop(_) => "margin-top",
        Property::MarginRight(_) => "margin-right",
        Property::MarginBottom(_) => "margin-bottom",
        Property::MarginLeft(_) => "margin-left",
        Property::PaddingTop(_) => "padding-top",
        Property::PaddingRight(_) => "padding-right",
        Property::PaddingBottom(_) => "padding-bottom",
        Property::PaddingLeft(_) => "padding-left",
        Property::FontSize(_) => "font-size",
        Property::FontFamily(_) => "font-family",
        Property::FontWeight(_) => "font-weight",
        Property::BorderTopWidth(_) => "border-top-width",
        Property::BorderRightWidth(_) => "border-right-width",
        Property::BorderBottomWidth(_) => "border-bottom-width",
        Property::BorderLeftWidth(_) => "border-left-width",
        Property::BorderTopColor(_) => "border-top-color",
        Property::BorderRightColor(_) => "border-right-color",
        Property::BorderBottomColor(_) => "border-bottom-color",
        Property::BorderLeftColor(_) => "border-left-color",
        Property::TextAlign(_) => "text-align",
        Property::LineHeight(_) => "line-height",
        _ => "",
    };

    (name.to_string(), css_string)
}

/// Parse a selector list string into our Selector types
fn parse_selector_list(selector_str: &str) -> Vec<Selector> {
    selector_str
        .split(',')
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(parse_single_selector)
        .collect()
}

/// Parse a single selector string
fn parse_single_selector(selector_str: &str) -> Selector {
    let selector_str = selector_str.trim();

    if selector_str == "*" {
        return Selector::Universal;
    }

    // Simple parsing - handle basic selectors
    // For compound selectors like "div.class#id", we'd need more complex parsing
    if selector_str.starts_with('#') {
        Selector::Id(selector_str[1..].to_string())
    } else if selector_str.starts_with('.') {
        Selector::Class(selector_str[1..].to_string())
    } else if selector_str.contains('.') || selector_str.contains('#') {
        // Compound selector
        let mut parts = Vec::new();
        let mut current = String::new();
        let mut chars = selector_str.chars().peekable();

        while let Some(c) = chars.next() {
            match c {
                '.' | '#' => {
                    if !current.is_empty() {
                        if current.starts_with('#') {
                            parts.push(Selector::Id(current[1..].to_string()));
                        } else if current.starts_with('.') {
                            parts.push(Selector::Class(current[1..].to_string()));
                        } else {
                            parts.push(Selector::Type(current));
                        }
                        current = String::new();
                    }
                    current.push(c);
                }
                _ => {
                    current.push(c);
                }
            }
        }

        if !current.is_empty() {
            if current.starts_with('#') {
                parts.push(Selector::Id(current[1..].to_string()));
            } else if current.starts_with('.') {
                parts.push(Selector::Class(current[1..].to_string()));
            } else {
                parts.push(Selector::Type(current));
            }
        }

        if parts.len() == 1 {
            parts.pop().unwrap()
        } else {
            Selector::Compound(parts)
        }
    } else {
        // Type selector - take only the tag name part (ignore pseudo-classes, etc.)
        let tag = selector_str
            .split(&[':', '[', ' '][..])
            .next()
            .unwrap_or(selector_str);
        Selector::Type(tag.to_string())
    }
}

/// Parse inline style attribute
pub fn parse_inline_style(style: &str) -> HashMap<String, String> {
    let mut declarations = HashMap::new();

    for decl in style.split(';') {
        let decl = decl.trim();
        if decl.is_empty() {
            continue;
        }

        if let Some((name, value)) = decl.split_once(':') {
            declarations.insert(name.trim().to_string(), value.trim().to_string());
        }
    }

    declarations
}

/// Extract all stylesheets from a document
pub fn extract_styles(doc: &Document) -> StyleSheet {
    let mut stylesheet = StyleSheet::new();
    let doc_node = Node::Document(doc.clone());

    // Find all <style> elements
    let style_elements = find_elements_by_tag(&doc_node, "style");
    for style_elem in style_elements {
        // Get the text content of the style element
        let css_text: String = style_elem
            .children
            .iter()
            .filter_map(|n| match n {
                Node::Text(t) => Some(t.as_str()),
                _ => None,
            })
            .collect();

        if !css_text.is_empty() {
            let parsed = StyleSheet::parse(&css_text);
            stylesheet.merge(parsed);
        }
    }

    stylesheet
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_css() {
        let css = r#"
            body {
                background-color: white;
                color: black;
            }
            .container {
                width: 800px;
            }
            #header {
                height: 60px;
            }
        "#;

        let stylesheet = StyleSheet::parse(css);
        assert!(!stylesheet.rules.is_empty());
    }

    #[test]
    fn test_selector_matching() {
        let mut elem = Element::new("div");
        elem.attributes.insert("class".to_string(), "container main".to_string());
        elem.attributes.insert("id".to_string(), "content".to_string());

        assert!(Selector::Universal.matches(&elem));
        assert!(Selector::Type("div".to_string()).matches(&elem));
        assert!(Selector::Class("container".to_string()).matches(&elem));
        assert!(Selector::Class("main".to_string()).matches(&elem));
        assert!(Selector::Id("content".to_string()).matches(&elem));
        assert!(!Selector::Class("other".to_string()).matches(&elem));
    }

    #[test]
    fn test_parse_inline_style() {
        let style = "color: red; background-color: blue; font-size: 16px";
        let declarations = parse_inline_style(style);

        assert_eq!(declarations.get("color"), Some(&"red".to_string()));
        assert_eq!(declarations.get("background-color"), Some(&"blue".to_string()));
        assert_eq!(declarations.get("font-size"), Some(&"16px".to_string()));
    }

    #[test]
    fn test_specificity() {
        assert_eq!(Selector::Universal.specificity(), (0, 0, 0));
        assert_eq!(Selector::Type("div".to_string()).specificity(), (0, 0, 1));
        assert_eq!(Selector::Class("foo".to_string()).specificity(), (0, 1, 0));
        assert_eq!(Selector::Id("bar".to_string()).specificity(), (1, 0, 0));
    }
}
