use iced::widget::{button, column, container, row, scrollable, text, text_input, Space};
use iced::{Element, Length, Subscription, Task};
use url::Url;

use crate::layout::{build_layout_tree, get_tree_height, layout, Dimensions, LayoutBox, Rect};
use crate::network::fetcher::{self, FetchError};
use crate::parser::{extract_styles, extract_text, parse_html, Document, Node, StyleSheet};
use crate::style::style_tree;

#[derive(Debug, Clone)]
pub enum Message {
    UrlInputChanged(String),
    Navigate,
    NavigateBack,
    NavigateForward,
    PageLoaded(Result<String, FetchError>),
}

/// Parsed and laid out page content
pub struct ParsedPage {
    pub document: Document,
    pub stylesheet: StyleSheet,
    pub text_content: String,
    pub layout_tree: LayoutBox,
    pub content_height: f32,
}

// Manual Clone implementation since LayoutBox contains Node which may have issues
impl Clone for ParsedPage {
    fn clone(&self) -> Self {
        Self {
            document: self.document.clone(),
            stylesheet: self.stylesheet.clone(),
            text_content: self.text_content.clone(),
            layout_tree: self.layout_tree.clone(),
            content_height: self.content_height,
        }
    }
}

impl std::fmt::Debug for ParsedPage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ParsedPage")
            .field("text_content", &self.text_content)
            .field("content_height", &self.content_height)
            .finish()
    }
}

#[derive(Debug, Clone)]
pub enum PageState {
    Empty,
    Loading,
    Loaded(Box<ParsedPage>),
    Error(String),
}

pub struct BrowserApp {
    url_input: String,
    current_url: Option<Url>,
    page_state: PageState,
    history: Vec<Url>,
    history_index: usize,
    viewport_width: f32,
}

impl BrowserApp {
    pub fn new() -> (Self, Task<Message>) {
        (
            Self {
                url_input: String::from("https://example.com"),
                current_url: None,
                page_state: PageState::Empty,
                history: Vec::new(),
                history_index: 0,
                viewport_width: 800.0,
            },
            Task::none(),
        )
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::UrlInputChanged(url) => {
                self.url_input = url;
                Task::none()
            }
            Message::Navigate => {
                let url_str = if !self.url_input.contains("://") {
                    format!("https://{}", self.url_input)
                } else {
                    self.url_input.clone()
                };

                match Url::parse(&url_str) {
                    Ok(url) => {
                        self.page_state = PageState::Loading;
                        self.current_url = Some(url.clone());

                        // Add to history
                        if self.history_index < self.history.len() {
                            self.history.truncate(self.history_index);
                        }
                        self.history.push(url.clone());
                        self.history_index = self.history.len();

                        Task::perform(fetcher::fetch_url(url), Message::PageLoaded)
                    }
                    Err(e) => {
                        self.page_state = PageState::Error(format!("Invalid URL: {}", e));
                        Task::none()
                    }
                }
            }
            Message::NavigateBack => {
                if self.history_index > 1 {
                    self.history_index -= 1;
                    let url = self.history[self.history_index - 1].clone();
                    self.current_url = Some(url.clone());
                    self.url_input = url.to_string();
                    self.page_state = PageState::Loading;
                    Task::perform(fetcher::fetch_url(url), Message::PageLoaded)
                } else {
                    Task::none()
                }
            }
            Message::NavigateForward => {
                if self.history_index < self.history.len() {
                    self.history_index += 1;
                    let url = self.history[self.history_index - 1].clone();
                    self.current_url = Some(url.clone());
                    self.url_input = url.to_string();
                    self.page_state = PageState::Loading;
                    Task::perform(fetcher::fetch_url(url), Message::PageLoaded)
                } else {
                    Task::none()
                }
            }
            Message::PageLoaded(result) => {
                match result {
                    Ok(html) => {
                        // Debug: print HTML length
                        eprintln!("Received HTML: {} bytes", html.len());

                        // Parse HTML into DOM
                        let document = parse_html(&html);
                        eprintln!("Parsed document with {} children", document.children.len());

                        // Extract stylesheets
                        let stylesheet = extract_styles(&document);

                        // Extract text content for display
                        let text_content = extract_text(&document);
                        eprintln!("Extracted text: {} chars", text_content.len());
                        if text_content.len() < 500 {
                            eprintln!("Text content: {:?}", text_content);
                        }

                        // Build styled tree
                        let styled = style_tree(&Node::Document(document.clone()), &stylesheet, None);

                        // Build layout tree
                        let mut layout_tree = build_layout_tree(&styled);

                        // Perform layout
                        let containing_block = Dimensions {
                            content: Rect::new(0.0, 0.0, self.viewport_width, 0.0),
                            ..Default::default()
                        };
                        layout(&mut layout_tree, containing_block);

                        // Calculate content height
                        let content_height = get_tree_height(&layout_tree);

                        self.page_state = PageState::Loaded(Box::new(ParsedPage {
                            document,
                            stylesheet,
                            text_content,
                            layout_tree,
                            content_height,
                        }));
                    }
                    Err(e) => {
                        self.page_state = PageState::Error(e.to_string());
                    }
                }
                Task::none()
            }
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        let can_go_back = self.history_index > 1;
        let can_go_forward = self.history_index < self.history.len();

        // Navigation bar
        let back_btn = button("<")
            .on_press_maybe(can_go_back.then_some(Message::NavigateBack))
            .padding(8);

        let forward_btn = button(">")
            .on_press_maybe(can_go_forward.then_some(Message::NavigateForward))
            .padding(8);

        let url_input = text_input("Enter URL...", &self.url_input)
            .on_input(Message::UrlInputChanged)
            .on_submit(Message::Navigate)
            .padding(8)
            .width(Length::Fill);

        let go_btn = button("Go")
            .on_press(Message::Navigate)
            .padding(8);

        let nav_bar = row![back_btn, forward_btn, url_input, go_btn]
            .spacing(5)
            .padding(10);

        // Content area
        let content: Element<Message> = match &self.page_state {
            PageState::Empty => {
                container(text("Enter a URL and press Go to browse"))
                    .center_x(Length::Fill)
                    .center_y(Length::Fill)
                    .into()
            }
            PageState::Loading => {
                container(text("Loading..."))
                    .center_x(Length::Fill)
                    .center_y(Length::Fill)
                    .into()
            }
            PageState::Loaded(page) => {
                // For now, display text content
                // TODO: Replace with canvas-based rendering
                scrollable(
                    container(
                        text(&page.text_content)
                            .size(14)
                            .color(iced::Color::BLACK)
                    )
                    .padding(10)
                    .width(Length::Fill)
                    .style(|_theme| container::Style {
                        background: Some(iced::Background::Color(iced::Color::WHITE)),
                        ..Default::default()
                    }),
                )
                .height(Length::Fill)
                .into()
            }
            PageState::Error(err) => {
                container(
                    column![
                        text("Error loading page").size(18),
                        Space::with_height(10),
                        text(err).size(14),
                    ]
                )
                .center_x(Length::Fill)
                .center_y(Length::Fill)
                .into()
            }
        };

        // Status bar
        let status_text = match (&self.current_url, &self.page_state) {
            (Some(url), PageState::Loaded(page)) => {
                format!("{} | {} chars | Layout: {:.0}px", url, page.text_content.len(), page.content_height)
            }
            (Some(url), _) => url.to_string(),
            (None, _) => "Ready".to_string(),
        };
        let status_bar = container(text(status_text).size(12)).padding(5);

        // Main layout
        column![nav_bar, content, status_bar]
            .height(Length::Fill)
            .into()
    }

    pub fn subscription(&self) -> Subscription<Message> {
        Subscription::none()
    }
}
