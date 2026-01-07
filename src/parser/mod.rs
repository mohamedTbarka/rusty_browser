pub mod css;
pub mod dom;
pub mod html;

pub use css::{extract_styles, parse_inline_style, Selector, StyleRule, StyleSheet};
pub use dom::{print_dom, Document, Element, Node};
pub use html::{extract_text, find_element_by_id, find_elements_by_tag, parse_html};
