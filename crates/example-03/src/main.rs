mod text_input;

use std::path::{Path, PathBuf};

use anyhow::Context as _;
use gpui::{
    actions, div, prelude::*, px, rgb, rgba, size, white, App, Application, AsyncApp, Bounds,
    Context, CursorStyle, Entity, FontWeight, KeyBinding, MouseButton, MouseUpEvent,
    StatefulInteractiveElement, WeakEntity, Window, WindowBounds, WindowOptions,
};
use grep::{
    regex::RegexMatcherBuilder,
    searcher::{sinks::UTF8, SearcherBuilder},
};
use ignore::WalkBuilder;
use text_input::{install_text_input_bindings, TextInput};

const MAX_RESULTS: usize = 200;
const SAMPLE_QUERIES: &[&str] = &["Application::new", "Entity::update", "cx.open_window"];

actions!(ripgrep_ui, [RunSearch, QuitApp]);

#[derive(Clone, Debug)]
struct SearchHit {
    path: String,
    line_number: u64,
    line: String,
}

struct RipgrepExample {
    query: Entity<TextInput>,
    root: PathBuf,
    status: String,
    results: Vec<SearchHit>,
    last_error: Option<String>,
    searching: bool,
    generation: u64,
}

impl RipgrepExample {
    fn new(cx: &mut Context<Self>) -> Self {
        let query = cx.new(|cx| TextInput::new(cx, "Regex query", "Application"));
        Self {
            query,
            root: workspace_root(),
            status: "Type a regex or tap a chip to start searching.".into(),
            results: Vec::new(),
            last_error: None,
            searching: false,
            generation: 0,
        }
    }

    fn on_search_click(&mut self, _: &MouseUpEvent, window: &mut Window, cx: &mut Context<Self>) {
        self.start_search(window, cx);
    }

    fn handle_run_search(&mut self, _: &RunSearch, window: &mut Window, cx: &mut Context<Self>) {
        self.start_search(window, cx);
    }

    fn apply_chip(
        &mut self,
        value: String,
        _event: &MouseUpEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let _ = self
            .query
            .update(cx, |input, cx| input.set_text(value.clone(), cx));
        self.start_search(window, cx);
    }

    fn start_search(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        if self.searching {
            // Invalidate the in-flight task and start over.
            self.generation = self.generation.wrapping_add(1);
        }

        let raw_query = self.query.read(cx).text().to_string();
        let trimmed = raw_query.trim().to_string();
        if trimmed.is_empty() {
            self.status = "Enter a regex before searching.".into();
            self.last_error = None;
            self.searching = false;
            cx.notify();
            return;
        }

        self.searching = true;
        self.status = format!("Searching for \"{trimmed}\" …");
        self.last_error = None;
        cx.notify();

        let root = self.root.clone();
        let generation = self.generation.wrapping_add(1);
        self.generation = generation;
        cx.spawn(move |view: WeakEntity<Self>, cx: &mut AsyncApp| {
            let mut async_app = cx.clone();
            let _ = cx;
            async move {
                let query = trimmed;
                let search_task = async_app
                    .background_executor()
                    .spawn(async move { run_search(query, root, MAX_RESULTS) });
                let result = search_task.await;

                if let Some(view) = view.upgrade() {
                    let _ = view.update(&mut async_app, |view, cx| {
                        if view.generation != generation {
                            return;
                        }

                        view.searching = false;
                        match result {
                            Ok(matches) => {
                                view.results = matches;
                                view.status = format!(
                                    "Showing {} match(es). {}",
                                    view.results.len(),
                                    if view.results.len() >= MAX_RESULTS {
                                        "Results truncated to keep the UI responsive."
                                    } else {
                                        "Search completed."
                                    }
                                );
                                view.last_error = None;
                            }
                            Err(err) => {
                                view.results.clear();
                                view.status = "Search failed.".into();
                                view.last_error = Some(err.to_string());
                            }
                        }
                        cx.notify();
                    });
                }
            }
        })
        .detach();
    }
}

impl Render for RipgrepExample {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let chips = SAMPLE_QUERIES
            .iter()
            .map(|label| {
                let chip_text = label.to_string();
                div()
                    .px_3()
                    .py_1()
                    .rounded(px(999.))
                    .bg(rgb(0x2b2b40))
                    .text_color(white())
                    .text_sm()
                    .cursor(CursorStyle::PointingHand)
                    .child(*label)
                    .hover(|style| style.bg(rgb(0x3f3f5c)))
                    .on_mouse_up(
                        MouseButton::Left,
                        cx.listener(move |this, event, window, cx| {
                            this.apply_chip(chip_text.clone(), event, window, cx);
                        }),
                    )
            })
            .collect::<Vec<_>>();

        let status_color = if self.searching {
            rgba(0xfcc419ff)
        } else if self.last_error.is_some() {
            rgba(0xff6b6bff)
        } else {
            rgba(0x6ee7b7ff)
        };

        let last_error = self.last_error.clone();

        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(rgb(0x11121a))
            .text_color(white())
            .gap_4()
            .p_4()
            .on_action(cx.listener(Self::handle_run_search))
            .child(
                div()
                    .flex_row()
                    .gap_3()
                    .items_center()
                    .child(div().flex_1().child(self.query.clone()))
                    .child({
                        let mut button = div()
                            .px_4()
                            .py_2()
                            .rounded(px(6.))
                            .bg(if self.searching {
                                rgba(0x3d3d54ff)
                            } else {
                                rgba(0x4c6ef5ff)
                            })
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(if self.searching {
                                "Searching…"
                            } else {
                                "Search"
                            });
                        if !self.searching {
                            button = button.cursor(CursorStyle::PointingHand);
                        }
                        button.on_mouse_up(MouseButton::Left, cx.listener(Self::on_search_click))
                    }),
            )
            .child(
                div()
                    .flex_row()
                    .flex_wrap()
                    .gap_2()
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgba(0xffffff88))
                            .child(format!("Root: {}", self.root.display())),
                    )
                    .children(chips),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(status_color)
                    .child(self.status.clone()),
            )
            .child(last_error.map_or_else(
                || div(),
                |err| div().text_sm().text_color(rgba(0xff6b6bff)).child(err),
            ))
            .child(
                div()
                    .flex_1()
                    .id("results-panel")
                    .overflow_y_scroll()
                    .border_1()
                    .border_color(rgba(0xffffff15))
                    .rounded(px(6.))
                    .p_3()
                    .gap_3()
                    .flex_col()
                    .child(if self.results.is_empty() && !self.searching {
                        div()
                            .text_sm()
                            .text_color(rgba(0xffffff80))
                            .child("No results yet. Try searching for \"Application::new\".")
                    } else {
                        let items = self.results.iter().enumerate().map(|(idx, hit)| {
                            div()
                                .id(idx)
                                .flex_col()
                                .gap_1()
                                .border_b_1()
                                .border_color(rgba(0xffffff22))
                                .pb_2()
                                .child(
                                    div()
                                        .text_sm()
                                        .text_color(rgba(0xffffffaa))
                                        .child(format!("{}:{}", hit.path, hit.line_number)),
                                )
                                .child(div().text_sm().text_color(white()).child(hit.line.clone()))
                        });
                        div().flex_col().gap_2().children(items)
                    }),
            )
    }
}

fn run_search(query: String, root: PathBuf, limit: usize) -> anyhow::Result<Vec<SearchHit>> {
    let matcher = RegexMatcherBuilder::new()
        .case_smart(true)
        .build(&query)
        .with_context(|| format!("invalid regex: {query}"))?;
    let mut searcher = SearcherBuilder::new().line_number(true).build();
    let walker = WalkBuilder::new(&root)
        .hidden(false)
        .follow_links(false)
        .git_ignore(true)
        .git_global(true)
        .git_exclude(true)
        .build();

    let mut matches = Vec::new();
    for entry in walker {
        let dent = match entry {
            Ok(dent) => dent,
            Err(_) => continue,
        };
        if !dent.file_type().map(|ft| ft.is_file()).unwrap_or(false) {
            continue;
        }
        let path = dent.into_path();
        let relative = relative_label(&path, &root);
        let matches_ref = &mut matches;
        let _ = searcher.search_path(
            &matcher,
            &path,
            UTF8(|line_number, line| {
                if matches_ref.len() >= limit {
                    return Ok(false);
                }
                matches_ref.push(SearchHit {
                    path: relative.clone(),
                    line_number,
                    line: trim_snippet(line),
                });
                Ok(matches_ref.len() < limit)
            }),
        );
        if matches.len() >= limit {
            break;
        }
    }
    Ok(matches)
}

fn relative_label(path: &Path, root: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .display()
        .to_string()
}

fn trim_snippet(line: &str) -> String {
    const MAX_CHARS: usize = 160;
    let trimmed = line.trim_end_matches(['\r', '\n']);
    if trimmed.chars().count() > MAX_CHARS {
        format!("{}…", trimmed.chars().take(MAX_CHARS).collect::<String>())
    } else {
        trimmed.to_string()
    }
}

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")))
}

fn main() {
    Application::new().run(|cx: &mut App| {
        install_text_input_bindings(cx);
        cx.bind_keys([
            KeyBinding::new("enter", RunSearch, None),
            KeyBinding::new("cmd-q", QuitApp, None),
        ]);
        cx.on_action(|_: &QuitApp, cx| cx.quit());

        let bounds = Bounds::centered(None, size(px(900.), px(640.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(Default::default()),
                ..Default::default()
            },
            |_, cx| cx.new(RipgrepExample::new),
        )
        .unwrap();
        cx.activate(true);
    });
}
