use scraper::{ElementRef, Html, Node as ScraperNode};
use std::collections::HashMap;

use super::dom::{Document, Element, Node};

/// Parse HTML string into our DOM tree
pub fn parse_html(html: &str) -> Document {
    let parsed = Html::parse_document(html);
    let mut document = Document::new();

    // Get the root element (usually <html>)
    let root = parsed.root_element();

    // Convert all children of the root
    for child in root.children() {
        if let Some(node) = convert_node_ref(child) {
            document.children.push(node);
        }
    }

    // If still empty, convert the root element itself
    if document.children.is_empty() {
        if let Some(node) = convert_element_ref(root) {
            document.children.push(node);
        }
    }

    document
}

/// Convert a scraper NodeRef to our DOM node
fn convert_node_ref(node_ref: ego_tree::NodeRef<ScraperNode>) -> Option<Node> {
    match node_ref.value() {
        ScraperNode::Element(elem) => {
            let tag_name = elem.name().to_string();

            // Skip script and noscript elements
            if tag_name == "script" || tag_name == "noscript" {
                return None;
            }

            let mut attributes = HashMap::new();
            for (name, value) in elem.attrs() {
                attributes.insert(name.to_string(), value.to_string());
            }

            let mut element = Element {
                tag_name,
                attributes,
                children: Vec::new(),
            };

            // Recursively convert children
            for child in node_ref.children() {
                if let Some(child_node) = convert_node_ref(child) {
                    element.children.push(child_node);
                }
            }

            Some(Node::Element(element))
        }
        ScraperNode::Text(text) => {
            let content = text.text.to_string();
            // Skip empty text nodes
            if content.trim().is_empty() {
                None
            } else {
                Some(Node::Text(content))
            }
        }
        _ => None,
    }
}

/// Convert a scraper ElementRef to our DOM node
fn convert_element_ref(elem_ref: ElementRef) -> Option<Node> {
    let elem = elem_ref.value();
    let tag_name = elem.name().to_string();

    // Skip script and noscript elements
    if tag_name == "script" || tag_name == "noscript" {
        return None;
    }

    let mut attributes = HashMap::new();
    for (name, value) in elem.attrs() {
        attributes.insert(name.to_string(), value.to_string());
    }

    let mut element = Element {
        tag_name,
        attributes,
        children: Vec::new(),
    };

    // Recursively convert children
    for child in elem_ref.children() {
        if let Some(child_node) = convert_node_ref(child) {
            element.children.push(child_node);
        }
    }

    Some(Node::Element(element))
}

/// Extract all text content from the document
pub fn extract_text(doc: &Document) -> String {
    let mut text = String::new();
    for child in &doc.children {
        extract_text_recursive(child, &mut text);
    }
    text
}

fn extract_text_recursive(node: &Node, output: &mut String) {
    match node {
        Node::Document(doc) => {
            for child in &doc.children {
                extract_text_recursive(child, output);
            }
        }
        Node::Element(elem) => {
            let tag_lower = elem.tag_name.to_lowercase();
            // Skip hidden elements
            if tag_lower == "style" || tag_lower == "head" || tag_lower == "script" {
                return;
            }

            // Add line break before block elements
            if elem.is_block() && !output.is_empty() && !output.ends_with('\n') {
                output.push('\n');
            }

            for child in &elem.children {
                extract_text_recursive(child, output);
            }

            // Add line break after block elements
            if elem.is_block() && !output.ends_with('\n') {
                output.push('\n');
            }

            // Special handling for br
            if elem.tag_name == "br" {
                output.push('\n');
            }
        }
        Node::Text(text) => {
            // Normalize whitespace
            let normalized: String = text
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
            if !normalized.is_empty() {
                if !output.is_empty() && !output.ends_with(' ') && !output.ends_with('\n') {
                    output.push(' ');
                }
                output.push_str(&normalized);
            }
        }
    }
}

/// Find all elements with a specific tag name
pub fn find_elements_by_tag<'a>(node: &'a Node, tag_name: &str) -> Vec<&'a Element> {
    let mut results = Vec::new();
    find_elements_by_tag_recursive(node, tag_name, &mut results);
    results
}

fn find_elements_by_tag_recursive<'a>(
    node: &'a Node,
    tag_name: &str,
    results: &mut Vec<&'a Element>,
) {
    match node {
        Node::Document(doc) => {
            for child in &doc.children {
                find_elements_by_tag_recursive(child, tag_name, results);
            }
        }
        Node::Element(elem) => {
            if elem.tag_name.eq_ignore_ascii_case(tag_name) {
                results.push(elem);
            }
            for child in &elem.children {
                find_elements_by_tag_recursive(child, tag_name, results);
            }
        }
        Node::Text(_) => {}
    }
}

/// Find element by ID
pub fn find_element_by_id<'a>(node: &'a Node, id: &str) -> Option<&'a Element> {
    match node {
        Node::Document(doc) => {
            for child in &doc.children {
                if let Some(found) = find_element_by_id(child, id) {
                    return Some(found);
                }
            }
            None
        }
        Node::Element(elem) => {
            if elem.id() == Some(id) {
                return Some(elem);
            }
            for child in &elem.children {
                if let Some(found) = find_element_by_id(child, id) {
                    return Some(found);
                }
            }
            None
        }
        Node::Text(_) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_html() {
        let html = r#"
            <!DOCTYPE html>
            <html>
                <head><title>Test</title></head>
                <body>
                    <h1>Hello World</h1>
                    <p>This is a paragraph.</p>
                </body>
            </html>
        "#;

        let doc = parse_html(html);
        assert!(!doc.children.is_empty());

        let text = extract_text(&doc);
        assert!(text.contains("Hello World"));
        assert!(text.contains("This is a paragraph"));
    }

    #[test]
    fn test_find_elements() {
        let html = r#"
            <html>
                <body>
                    <p id="first">First paragraph</p>
                    <p>Second paragraph</p>
                </body>
            </html>
        "#;

        let doc = parse_html(html);
        let doc_node = Node::Document(doc);

        let paragraphs = find_elements_by_tag(&doc_node, "p");
        assert_eq!(paragraphs.len(), 2);

        let first = find_element_by_id(&doc_node, "first");
        assert!(first.is_some());
        assert_eq!(first.unwrap().tag_name, "p");
    }
}
