use std::collections::HashMap;

/// Represents a node in the DOM tree
#[derive(Debug, Clone)]
pub enum Node {
    Document(Document),
    Element(Element),
    Text(String),
}

/// The root document node
#[derive(Debug, Clone)]
pub struct Document {
    pub children: Vec<Node>,
}

/// An HTML element with tag name, attributes, and children
#[derive(Debug, Clone)]
pub struct Element {
    pub tag_name: String,
    pub attributes: HashMap<String, String>,
    pub children: Vec<Node>,
}

impl Document {
    pub fn new() -> Self {
        Self {
            children: Vec::new(),
        }
    }
}

impl Default for Document {
    fn default() -> Self {
        Self::new()
    }
}

impl Element {
    pub fn new(tag_name: impl Into<String>) -> Self {
        Self {
            tag_name: tag_name.into(),
            attributes: HashMap::new(),
            children: Vec::new(),
        }
    }

    /// Get an attribute value by name
    pub fn get_attr(&self, name: &str) -> Option<&str> {
        self.attributes.get(name).map(|s| s.as_str())
    }

    /// Check if element has a specific class
    pub fn has_class(&self, class_name: &str) -> bool {
        self.attributes
            .get("class")
            .map(|classes| classes.split_whitespace().any(|c| c == class_name))
            .unwrap_or(false)
    }

    /// Get the id attribute
    pub fn id(&self) -> Option<&str> {
        self.get_attr("id")
    }

    /// Get inline style attribute
    pub fn inline_style(&self) -> Option<&str> {
        self.get_attr("style")
    }

    /// Check if this is a block-level element
    pub fn is_block(&self) -> bool {
        matches!(
            self.tag_name.to_lowercase().as_str(),
            "html" | "body" | "article" | "section" | "nav" | "aside" |
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" |
            "header" | "footer" | "address" |
            "p" | "hr" | "pre" | "blockquote" |
            "ol" | "ul" | "li" | "dl" | "dt" | "dd" |
            "figure" | "figcaption" | "main" |
            "div" | "table" | "form" | "fieldset" | "legend" |
            "details" | "summary"
        )
    }

    /// Check if this is a void element (self-closing)
    pub fn is_void(&self) -> bool {
        matches!(
            self.tag_name.as_str(),
            "area" | "base" | "br" | "col" | "embed" | "hr" | "img" |
            "input" | "link" | "meta" | "param" | "source" | "track" | "wbr"
        )
    }
}

impl Node {
    /// Get text content of this node and all descendants
    pub fn text_content(&self) -> String {
        match self {
            Node::Document(doc) => doc
                .children
                .iter()
                .map(|n| n.text_content())
                .collect::<Vec<_>>()
                .join(""),
            Node::Element(elem) => elem
                .children
                .iter()
                .map(|n| n.text_content())
                .collect::<Vec<_>>()
                .join(""),
            Node::Text(text) => text.clone(),
        }
    }

    /// Check if this node is an element with the given tag name
    pub fn is_element(&self, tag_name: &str) -> bool {
        matches!(self, Node::Element(e) if e.tag_name.eq_ignore_ascii_case(tag_name))
    }

    /// Get as element if this is an element node
    pub fn as_element(&self) -> Option<&Element> {
        match self {
            Node::Element(e) => Some(e),
            _ => None,
        }
    }

    /// Get as mutable element if this is an element node
    pub fn as_element_mut(&mut self) -> Option<&mut Element> {
        match self {
            Node::Element(e) => Some(e),
            _ => None,
        }
    }
}

/// Pretty print the DOM tree for debugging
pub fn print_dom(node: &Node, indent: usize) {
    let prefix = "  ".repeat(indent);
    match node {
        Node::Document(doc) => {
            println!("{}#document", prefix);
            for child in &doc.children {
                print_dom(child, indent + 1);
            }
        }
        Node::Element(elem) => {
            let attrs: Vec<_> = elem
                .attributes
                .iter()
                .map(|(k, v)| format!("{}=\"{}\"", k, v))
                .collect();
            if attrs.is_empty() {
                println!("{}<{}>", prefix, elem.tag_name);
            } else {
                println!("{}<{} {}>", prefix, elem.tag_name, attrs.join(" "));
            }
            for child in &elem.children {
                print_dom(child, indent + 1);
            }
        }
        Node::Text(text) => {
            let trimmed = text.trim();
            if !trimmed.is_empty() {
                // Truncate long text for display
                let display = if trimmed.len() > 50 {
                    format!("{}...", &trimmed[..50])
                } else {
                    trimmed.to_string()
                };
                println!("{}\"{}\"", prefix, display);
            }
        }
    }
}
