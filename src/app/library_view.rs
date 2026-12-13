//! Library grid and the per-series page (issue list + tracking).

use std::path::Path;

use cosmic::iced::widget::mouse_area;
use cosmic::iced::{Alignment, Background, Color, ContentFit, Length};
use cosmic::widget::{self, icon};
use cosmic::Element;

use super::{error_banner, App, Message};
use crate::library::{IssueEntry, SeriesEntry};
use crate::scan::{THUMB_H, THUMB_W};
use crate::settings::LibrarySource;

/// Pre-filtered and pre-sorted view of the library (indices into
/// `App::library_entries`), rebuilt only when the library, filters, or
/// visibility change instead of on every `view()` frame.
#[derive(Default)]
pub(super) struct LibraryLayout {
    pub sources_present: Vec<LibrarySource>,
    pub has_visible: bool,
    pub continue_reading: Vec<usize>,
    pub sections: Vec<(String, Vec<usize>)>,
}

/// Shelf cards are shown at half the thumbnail resolution (crisp on HiDPI).
const CARD_W: f32 = THUMB_W as f32 / 2.0;
const CARD_H: f32 = THUMB_H as f32 / 2.0;

pub(super) fn library_scroll_id() -> widget::Id {
    widget::Id::new("library-page")
}

pub(super) fn series_scroll_id() -> widget::Id {
    widget::Id::new("series-page")
}

pub(super) fn scroll_to(id: widget::Id, y: f32) -> cosmic::Task<cosmic::Action<Message>> {
    use cosmic::iced::widget::scrollable::{scroll_to, AbsoluteOffset};
    scroll_to(id, AbsoluteOffset { x: None, y: Some(y) })
}

/// Further down the series page than this, Back to top shows. Where the page
/// is reaches the app in steps this size (`scroll_bucket`), so the button
/// comes and goes right at it.
const BACK_TO_TOP_AFTER: f32 = 400.0;

/// Moves a page by `y` pixels, down when positive.
pub(super) fn scroll_by(id: widget::Id, y: f32) -> cosmic::Task<cosmic::Action<Message>> {
    use cosmic::iced::widget::scrollable::{scroll_by, AbsoluteOffset};
    scroll_by(id, AbsoluteOffset { x: 0.0, y })
}

/// Where a page is scrolled reaches the app every 400 px and once it
/// settles, not on every frame (see `gestures`).
fn scroll_bucket(message: &Message) -> Option<i32> {
    match message {
        Message::LibraryScrolled(y) | Message::SeriesScrolled(y) => Some((y / BACK_TO_TOP_AFTER).floor() as i32),
        _ => None,
    }
}

/// "Story & Art: Hajime Isayama", the label a little heavier than the rest.
pub(super) fn labelled<'a>(label: &str, value: &str) -> Element<'a, Message> {
    use cosmic::iced::widget::{rich_text, span};
    let spans: Vec<cosmic::iced::advanced::text::Span<'a, (), cosmic::iced::Font>> = vec![
        span(format!("{label}: ")).font(cosmic::font::semibold()),
        span(value.to_string()).font(cosmic::font::default()),
    ];
    rich_text(spans).size(14.0).width(Length::Fill).into()
}

/// A catalog book's details (see `opds::Record`): its links, then a line
/// for each fact, the remarks last and small.
pub(super) fn record_details<'a>(record: &crate::opds::Record, remarks: bool) -> Option<Element<'a, Message>> {
    let mut col = widget::Column::new().spacing(6).max_width(760.0);
    for (what, url) in &record.links {
        col = col.push(widget::button::link(what.clone()).on_press(Message::OpenUrl(url.clone())));
    }
    for (label, value) in &record.facts {
        col = col.push(labelled(label, value));
    }
    let remarks = remarks && !record.remarks.is_empty();
    if remarks {
        col = col.push(widget::text::caption(record.remarks.join("  ·  ")).width(Length::Fill));
    }
    (remarks || !record.links.is_empty() || !record.facts.is_empty()).then(|| col.into())
}

/// Splits what AniList puts after a description, "(Source: Kodansha USA)
/// Note: Includes two extra chapters.", off it: the description, and the
/// rest for a smaller line below.
fn split_notes(text: &str) -> (String, String) {
    let Some(start) = text.rfind("(Source:") else {
        return (text.to_string(), String::new());
    };
    let Some(end) = text[start..].find(')').map(|i| start + i) else {
        return (text.to_string(), String::new());
    };
    let after = text[end + 1..].trim();
    // Anything else after it is more of the description.
    if !(after.is_empty() || after.starts_with("Note:") || after.starts_with("Notes:")) {
        return (text.to_string(), String::new());
    }
    let mut notes = text[start + 1..end].trim().to_string();
    if !after.is_empty() {
        notes.push_str("  ·  ");
        notes.push_str(after);
    }
    (text[..start].trim_end().to_string(), notes)
}

/// How much of a series' description shows before "More": about three lines.
const DESCRIPTION_CHARS: usize = 300;

/// The start of a long text, cut between words; `None` when it's short
/// enough (or nearly) to show whole.
fn excerpt(s: &str, max: usize) -> Option<String> {
    if s.chars().count() <= max + max / 4 {
        return None;
    }
    let head: String = s.chars().take(max).collect();
    let cut = head.rfind(char::is_whitespace).unwrap_or(head.len());
    let head = head[..cut].trim_end_matches(|c: char| c.is_whitespace() || ",;:.-–—".contains(c));
    Some(format!("{head}…"))
}

fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        format!(
            "{}…",
            s.chars().take(max - 1).collect::<String>().trim_end()
        )
    }
}

pub(super) fn progress_bar<'a>(fraction: f32) -> Element<'a, Message> {
    cosmic::iced::widget::ProgressBar::new(0.0..=1.0, fraction)
        .girth(4.0)
        .into()
}

fn tint(alpha: f32) -> impl Fn(&cosmic::Theme) -> widget::container::Style {
    move |theme: &cosmic::Theme| {
        let accent: Color = theme.cosmic().accent_color().into();
        widget::container::Style {
            background: Some(Background::Color(Color { a: alpha, ..accent })),
            border: cosmic::iced::Border {
                radius: 6.0.into(),
                ..Default::default()
            },
            ..Default::default()
        }
    }
}

fn placeholder_cover<'a>(w: f32, h: f32, icon_name: &'static str) -> Element<'a, Message> {
    widget::container(icon::from_name(icon_name).size(40))
        .width(Length::Fixed(w))
        .height(Length::Fixed(h))
        .center_x(Length::Fixed(w))
        .center_y(Length::Fixed(h))
        .style(|_: &cosmic::Theme| widget::container::Style {
            background: Some(Background::Color(Color::from_rgba(0.5, 0.5, 0.5, 0.15))),
            border: cosmic::iced::Border {
                radius: 4.0.into(),
                ..Default::default()
            },
            ..Default::default()
        })
        .into()
}

/// Short status line for a shelf card.
fn card_subtitle(e: &SeriesEntry) -> String {
    if e.is_epub {
        // The author, like a bookshop label; "Book" when unknown.
        let author = e
            .creators
            .lines()
            .next()
            .and_then(|l| l.split_once(": "))
            .map(|(_, names)| names);
        let what = author.map(str::to_string).unwrap_or_else(|| fl!("book"));
        return if e.has_progress() {
            fl!(
                "book-chapter",
                what = what.as_str(),
                chapter = e.last_read_chapter + 1
            )
        } else {
            what
        };
    }
    if e.issue_count > 1 {
        if e.is_finished() {
            return fl!("issues-finished", count = e.issue_count);
        }
        if e.issues_read > 0 {
            return fl!("issues-read", read = e.issues_read, total = e.issue_count);
        }
        return fl!("issue-count", count = e.issue_count);
    }
    if e.is_finished() {
        return fl!("finished");
    }
    if e.total_pages > 0 {
        fl!("page-count", count = e.total_pages)
    } else {
        String::new()
    }
}

/// "Continue" line: which issue you're on and how far.
fn continue_label(e: &SeriesEntry) -> String {
    if e.is_epub {
        return fl!("chapter-number", chapter = e.last_read_chapter + 1);
    }
    if e.issue_count > 1 && !e.current_issue_label.is_empty() {
        let n = &e.current_issue_label;
        let label = if n.chars().all(|c| c.is_ascii_digit() || c == '.') {
            format!("#{n}")
        } else {
            truncate(n, 14)
        };
        // A Jellyfin chapter has no page count until it is opened.
        if e.current_issue_fraction <= 0.0 {
            return label;
        }
        return fl!(
            "issue-progress",
            label = label,
            percent = format!("{:.0}", e.current_issue_fraction * 100.0)
        );
    }
    format!("{:.0}%", e.progress_fraction() * 100.0)
}

impl App {
    /// The All / Local / Jellyfin picker at the left of the header: a pill
    /// with the current choice's icon, opening a menu of all three.
    pub(super) fn library_source_picker(&self) -> Element<'_, Message> {
        let current = if self.app_view == super::AppView::Wikipedia {
            if self.wiki_is_fandom() { LibrarySource::Fandom } else { LibrarySource::Wikipedia }
        } else {
            self.settings.library_source
        };
        let label = |src: LibrarySource| {
            LibrarySource::ALL
                .iter()
                .position(|s| *s == src)
                .map_or("", |i| self.labels.library_source[i].as_str())
        };

        let pill = widget::button::custom(
            widget::row::with_capacity(3)
                .spacing(8)
                .align_y(Alignment::Center)
                .push(widget::icon(source_icon(current)).size(16))
                .push(widget::text::body(label(current)))
                .push(widget::icon(ui_icon(CHEVRON_DOWN)).size(12)),
        )
        .class(cosmic::theme::Button::Standard)
        .padding([4, 12])
        .on_press(Message::ToggleLibraryMenu);

        let mut picker = widget::popover(pill)
            .position(widget::popover::Position::Bottom)
            .on_close(Message::CloseLibraryMenu);
        if self.library_menu {
            let present = self.sources_present();
            let mut menu = widget::column::with_capacity(LibrarySource::ALL.len()).spacing(2);
            // All first, then the sections in the order chosen in Settings.
            let order = std::iter::once(LibrarySource::All).chain(self.settings.menu());
            for src in order {
                if src != LibrarySource::All && src != current && !present.contains(&src) {
                    continue;
                }
                let i = LibrarySource::ALL.iter().position(|s| *s == src).unwrap_or(0);
                let mut row = widget::row::with_capacity(3)
                    .spacing(10)
                    .align_y(Alignment::Center)
                    .push(widget::icon(source_icon(src)).size(16))
                    .push(
                        widget::text::body(self.labels.library_source[i].as_str())
                            .width(Length::Fill),
                    );
                if src == current {
                    row = row.push(widget::icon(ui_icon(CHECK)).size(16));
                }
                menu = menu.push(
                    widget::button::custom(row)
                        .class(cosmic::theme::Button::MenuItem)
                        .padding([6, 10])
                        .width(Length::Fill)
                        .on_press(Message::LibrarySource(i)),
                );
            }
            picker = picker.popup(
                widget::container(menu)
                    .padding(4)
                    .width(Length::Fixed(200.0))
                    .class(cosmic::theme::Container::Dropdown),
            );
        }
        picker.into()
    }

    /// The places the library has series from (Local, Jellyfin, OPDS), for
    /// the source dropdown (cached in `self.library_layout`).
    fn sources_present(&self) -> &[LibrarySource] {
        &self.library_layout.sources_present
    }

    /// Whether the library has series from more than one place, so the
    /// All / Local / Jellyfin / OPDS dropdown is worth having.
    pub(super) fn has_local_and_remote(&self) -> bool {
        self.library_layout.sources_present.len() > 1
    }

    /// Recomputes `self.library_layout` (sources menu, Continue Reading, and
    /// sorted shelf sections) whenever the library or its filters change.
    pub(super) fn rebuild_library_layout(&mut self) {
        let visible_all: Vec<usize> = self
            .library_entries
            .iter()
            .enumerate()
            .filter(|(_, e)| self.is_visible(e))
            .map(|(i, _)| i)
            .collect();

        let sources_present: Vec<LibrarySource> = self
            .settings
            .menu()
            .into_iter()
            .filter(|src| self.settings.shown(*src))
            .filter(|src| match src {
                // Pages of their own: there whenever they're on.
                LibrarySource::Wikipedia | LibrarySource::Fandom => true,
                // A catalog has its shelf (search and sections) under OPDS
                // even before anything is downloaded from it.
                LibrarySource::Opds if !self.opds.accounts.is_empty() => true,
                src => visible_all.iter().any(|&i| {
                    let e = &self.library_entries[i];
                    src.includes(&e.path, &e.library_root)
                }),
            })
            .collect();

        let visible: Vec<usize> = if sources_present.len() > 1 {
            let src = self.settings.library_source;
            visible_all
                .into_iter()
                .filter(|&i| {
                    let e = &self.library_entries[i];
                    src.includes(&e.path, &e.library_root)
                })
                .collect()
        } else {
            visible_all
        };

        let has_visible = !visible.is_empty();

        // ── Continue Reading ──────────────────────────────────────────────
        let mut continue_reading = Vec::new();
        if self.library_search.is_empty() && has_visible {
            let mut recent: Vec<usize> = visible
                .iter()
                .copied()
                .filter(|&i| {
                    let e = &self.library_entries[i];
                    e.has_progress() && !e.is_finished() && e.last_opened > 0
                })
                .collect();
            recent.sort_by_key(|&i| std::cmp::Reverse(self.library_entries[i].last_opened));
            recent.truncate(10);
            continue_reading = recent;
        }

        // ── Sections per library folder, then everything else ─────────────
        let mut sections: Vec<(String, Vec<usize>)> = Vec::new();
        if has_visible {
            for dir in &self.library_dirs {
                let root = dir.to_string_lossy().into_owned();
                let mut items: Vec<usize> = visible
                    .iter()
                    .copied()
                    .filter(|&i| {
                        let e = &self.library_entries[i];
                        e.library_root == root
                            || (e.library_root.is_empty() && Path::new(&e.path).starts_with(dir))
                    })
                    .collect();
                if items.is_empty() {
                    continue;
                }
                items.sort_by_cached_key(|&i| self.library_entries[i].name().to_lowercase());
                let name = dir
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or(root);
                sections.push((name, items));
            }
            // One section per remote library ("Manga · deepdish").
            let mut remote_roots: Vec<&str> = visible
                .iter()
                .map(|&i| self.library_entries[i].library_root.as_str())
                .filter(|r| crate::remote::is_key(r))
                .collect();
            remote_roots.sort_unstable();
            remote_roots.dedup();
            for root in remote_roots {
                let mut items: Vec<usize> = visible
                    .iter()
                    .copied()
                    .filter(|&i| self.library_entries[i].library_root == root)
                    .collect();
                items.sort_by_cached_key(|&i| self.library_entries[i].name().to_lowercase());
                let fallback = if crate::opds::is_key(root) {
                    "OPDS"
                } else {
                    "Jellyfin"
                };
                let name = self
                    .jf
                    .library_names
                    .get(root)
                    .cloned()
                    .unwrap_or_else(|| fallback.into());
                sections.push((name, items));
            }

            let mut other: Vec<usize> = visible
                .iter()
                .copied()
                .filter(|&i| {
                    let e = &self.library_entries[i];
                    e.library_root.is_empty()
                        && !self
                            .library_dirs
                            .iter()
                            .any(|d| Path::new(&e.path).starts_with(d))
                })
                .collect();
            if !other.is_empty() {
                other.sort_by_key(|&i| std::cmp::Reverse(self.library_entries[i].last_opened));
                sections.push((
                    if sections.is_empty() {
                        fl!("library")
                    } else {
                        fl!("opened-elsewhere")
                    },
                    other,
                ));
            }
        }

        self.library_layout = LibraryLayout {
            sources_present,
            has_visible,
            continue_reading,
            sections,
        };
    }

    /// Settings → Library menu: each section of the menu at the top left,
    /// in its order, with arrows to move it and a switch for it. Wikipedia
    /// and Fandom are turned on here; the others show when the library
    /// has books from them, unless they're switched off.
    pub(super) fn build_menu_section(&self) -> Element<'_, Message> {
        let order = self.settings.menu();
        let mut section = widget::settings::section().title(fl!("menu-title")).add(widget::text::caption(fl!("menu-note")));
        for (i, src) in order.iter().copied().enumerate() {
            let label = LibrarySource::ALL.iter().position(|s| *s == src).map_or(String::new(), |k| self.labels.library_source[k].clone());
            let note = match src {
                LibrarySource::Wikipedia => Some(fl!("menu-wikipedia-note")),
                LibrarySource::Fandom => Some(fl!("menu-fandom-note")),
                _ => None,
            };
            let arrow = |name: &'static str, by: i32, enabled: bool| {
                widget::button::icon(widget::icon::from_name(name))
                    .extra_small()
                    .on_press_maybe(enabled.then_some(Message::MenuMove(src, by)))
            };
            section = section.add(
                widget::settings::item_row(vec![
                    widget::icon(source_icon(src)).size(16).into(),
                    widget::column::with_capacity(2)
                        .spacing(2)
                        .width(Length::Fill)
                        .push(widget::text::body(label))
                        .push_maybe(note.map(widget::text::caption))
                        .into(),
                    super::tip(arrow("go-up-symbolic", -1, i > 0), fl!("menu-up")),
                    super::tip(arrow("go-down-symbolic", 1, i + 1 < order.len()), fl!("menu-down")),
                    widget::toggler(self.settings.shown(src)).on_toggle(move |on| Message::MenuShow(src, on)).into(),
                ])
                .spacing(10)
                .align_y(Alignment::Center),
            );
        }
        section.into()
    }

    /// Whether a server series belongs to an account that's still signed
    /// in. Series left behind by a removed account can't be opened.
    fn has_account(&self, e: &SeriesEntry) -> bool {
        let key = if crate::remote::is_key(&e.path) {
            &e.path
        } else {
            &e.library_root
        };
        crate::remote::parse_key(key)
            .is_some_and(|(account, _)| self.remote_account(account).is_some())
    }

    pub(super) fn view_library(&self) -> Element<'_, Message> {
        let mut col = widget::Column::new().spacing(20).padding(super::PAGE_PADDING);

        for banner in self.version_banners() {
            col = col.push(banner);
        }
        if let Some(err) = self.error.as_deref() {
            col = col.push(error_banner(err));
        }

        // Shown from the first lookup to the last, including the pauses
        // between them.
        let meta_left = self.meta_left();
        if let Some(dl) = self.download_status() {
            col = col.push(dl);
        }
        if let Some(idx) = self.index_status() {
            col = col.push(idx);
        }
        if let Some(e) = self.dl.error.as_deref() {
            col = col.push(
                widget::row::with_capacity(3)
                    .spacing(8)
                    .align_y(Alignment::Center)
                    .push(icon::from_name("dialog-warning-symbolic").size(16))
                    .push(
                        widget::text::caption(fl!("downloads-error", error = e))
                            .width(Length::Shrink),
                    )
                    .push(
                        widget::button::link(fl!("manage-downloads"))
                            .on_press(Message::Dl(super::DlMsg::OpenManager)),
                    )
                    .push(
                        widget::button::icon(icon::from_name("window-close-symbolic"))
                            .on_press(Message::Dl(super::DlMsg::DismissError)),
                    ),
            );
        }
        // Servers that can't be reached: their libraries show downloads only.
        let offline: Vec<String> = self
            .remote_accounts()
            .iter()
            .filter(|a| self.jf.offline.contains(&a.key()))
            .map(|a| a.server_name().to_string())
            .collect();
        if !offline.is_empty() {
            col = col.push(
                widget::row::with_capacity(2)
                    .spacing(8)
                    .align_y(Alignment::Center)
                    .push(icon::from_name("network-error-symbolic").size(16))
                    .push(widget::text::caption(fl!(
                        "servers-offline",
                        servers = offline.join(", ")
                    ))),
            );
        }
        if self.scans_pending > 0 || meta_left > 0 {
            let mut status = widget::Row::new().spacing(8).align_y(Alignment::Center);
            // libcosmic's own progress rings, kept small to sit with the
            // caption: spinning for scans (no total known), filling for
            // lookups.
            if self.scans_pending > 0 {
                status = status.push(widget::indeterminate_circular().size(14.0).bar_height(2.0));
                status = status.push(widget::text::caption(fl!(
                    "scanning-library",
                    left = self.scans_pending
                )));
            }
            if meta_left > 0 {
                let total = self.meta_done + meta_left;
                let percent = self.meta_done * 100 / total;
                status = status.push(
                    widget::determinate_circular(self.meta_done as f32 / total as f32)
                        .size(14.0)
                        .bar_height(2.0),
                );
                status = status.push(widget::text::caption(fl!(
                    "looking-up-metadata-progress",
                    percent = percent,
                    left = meta_left,
                    total = total
                )));
            }
            col = col.push(status);
        }

        // OPDS catalog shelves (compact, side-by-side) on the OPDS shelf;
        // with catalogs, that's the page even before anything's downloaded.
        let opds_shelf = self.settings.library_source == LibrarySource::Opds
            || (!self.has_local_and_remote() && self.has_catalogs());
        let shelf_only = opds_shelf && self.library_search.is_empty() && self.has_catalogs();

        if !self.library_layout.has_visible && !shelf_only {
            let msg = if self.library_search.is_empty() {
                fl!("library-empty-hint")
            } else {
                fl!("no-search-match")
            };
            col =
                col.push(
                    widget::container(
                        widget::Column::new()
                            .spacing(12)
                            .align_x(Alignment::Center)
                            .push(icon::from_name("library-symbolic").size(64))
                            .push(widget::text::title3(if self.library_search.is_empty() {
                                fl!("library-empty")
                            } else {
                                fl!("no-results")
                            }))
                            .push(widget::text::body(msg))
                            .push(
                                widget::Row::new()
                                    .spacing(8)
                                    .push(
                                        widget::button::standard(fl!("open-file"))
                                            .on_press(Message::OpenFile),
                                    )
                                    .push(
                                        widget::button::standard(fl!("open-folder"))
                                            .on_press(Message::OpenFolder),
                                    )
                                    .push_maybe(
                                        self.catalog_to_browse()
                                            .filter(|_| self.library_search.is_empty())
                                            .map(|c| {
                                                widget::button::standard(fl!(
                                                    "opds-browse-catalog",
                                                    catalog = c.name()
                                                ))
                                                .on_press(Message::Opds(
                                                    super::opds_view::OpdsMsg::BrowseCatalogs,
                                                ))
                                            }),
                                    )
                                    .push(
                                        widget::button::suggested(fl!("add-library-folder"))
                                            .on_press(Message::AddLibraryFolder),
                                    ),
                            ),
                    )
                    .width(Length::Fill)
                    .center_x(Length::Fill)
                    .padding(40),
                );
            return widget::container(col)
                .width(Length::Fill)
                .height(Length::Fill)
                .into();
        }

        let mut body = widget::Column::new().spacing(24);

        if self.library_search.is_empty() && opds_shelf {
            if let Some(section) = self.view_catalog_quick_sections() {
                body = body.push(section);
            }
        }

        // ── Continue Reading ──────────────────────────────────────────────
        if !self.library_layout.continue_reading.is_empty() {
            let mut row = widget::Row::new().spacing(16);
            for &i in &self.library_layout.continue_reading {
                if let Some(e) = self.library_entries.get(i) {
                    row = row.push(self.series_card(e, true));
                }
            }
            body = body
                .push(widget::text::title3(fl!("continue-reading")))
                .push(widget::scrollable::horizontal(row.padding([0, 0, 12, 0])));
        }

        // ── Cached sections (per library folder, remote roots, other) ─────
        for (name, items) in &self.library_layout.sections {
            let count = items.len();
            body = body
                .push(
                    widget::Row::new()
                        .spacing(8)
                        .align_y(Alignment::End)
                        .push(widget::text::title3(name.as_str()))
                        .push(widget::text::caption(format!("{count}"))),
                )
                .push(
                    widget::flex_row(
                        items
                            .iter()
                            .filter_map(|&i| self.library_entries.get(i))
                            .map(|e| self.series_card(e, false))
                            .collect(),
                    )
                    .row_spacing(20)
                    .column_spacing(16)
                    .width(Length::Fill),
                );
        }

        col = col.push(super::gestures::gestures(
            widget::scrollable(body.padding(super::SCROLLED_PADDING))
                .id(library_scroll_id())
                .on_scroll(|v| Message::LibraryScrolled(v.absolute_offset().y))
                .height(Length::Fill),
        )
        .throttle(scroll_bucket));
        widget::container(col)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }

    fn is_visible(&self, e: &SeriesEntry) -> bool {
        if self.hidden_paths.contains(&e.path) {
            return false;
        }
        if is_remote(e) {
            // While its server can't be reached, only what's downloaded.
            let key = if crate::remote::is_key(&e.path) {
                &e.path
            } else {
                &e.library_root
            };
            return self.has_account(e)
                && (!self.jellyfin_offline(key) || self.dl.has_series(&e.path));
        }
        !self.missing_roots.iter().any(|r| {
            let r = r.to_string_lossy();
            e.library_root == r
                || (e.library_root.is_empty() && Path::new(&e.path).starts_with(r.as_ref()))
        })
    }

    fn series_card<'a>(&'a self, e: &'a SeriesEntry, continuing: bool) -> Element<'a, Message> {
        let cover: Element<'_, Message> = match self.library_covers.get(&e.id) {
            Some(h) => widget::image(h.clone())
                .width(Length::Fixed(CARD_W))
                .height(Length::Fixed(CARD_H))
                .content_fit(ContentFit::Cover)
                .border_radius([4.0; 4])
                .into(),
            None => placeholder_cover(
                CARD_W,
                CARD_H,
                if e.is_epub {
                    "x-office-document-symbolic"
                } else {
                    "image-x-generic-symbolic"
                },
            ),
        };

        // Downloaded (some or all of it): a small badge on the cover.
        let cover: Element<'_, Message> = if self.dl.has_series(&e.path) {
            cosmic::iced::widget::stack![
                cover,
                widget::container(
                    widget::container(icon::from_name("folder-download-symbolic").size(14))
                        .padding(4)
                        .style(|theme: &cosmic::Theme| {
                            let mut bg: cosmic::iced::Color = theme.cosmic().bg_color().into();
                            bg.a = 0.85;
                            widget::container::Style {
                                background: Some(cosmic::iced::Background::Color(bg)),
                                text_color: Some(theme.cosmic().on_bg_color().into()),
                                icon_color: Some(theme.cosmic().on_bg_color().into()),
                                border: cosmic::iced::Border {
                                    radius: 10.0.into(),
                                    ..Default::default()
                                },
                                ..Default::default()
                            }
                        }),
                )
                .width(Length::Fixed(CARD_W))
                .align_right(Length::Fixed(CARD_W))
                .padding(6),
            ]
            .into()
        } else {
            cover
        };
        let mut card = widget::Column::new()
            .spacing(4)
            .width(Length::Fixed(CARD_W))
            .push(cover)
            .push(widget::text::body(truncate(e.name(), 34)).width(Length::Fixed(CARD_W)));

        if continuing {
            card = card.push(progress_bar(e.progress_fraction()));
            card = card.push(widget::text::caption(continue_label(e)));
        } else {
            let sub = card_subtitle(e);
            if !sub.is_empty() {
                card = card.push(widget::text::caption(sub));
            }
            if e.has_progress() && !e.is_finished() {
                card = card.push(progress_bar(e.progress_fraction()));
            }
        }

        // Continue Reading opens the reader; everything else its page, one-
        // shots included, for the description and the download button.
        let msg = if continuing {
            Message::OpenEntry {
                key: e.path.clone(),
                chapter: None,
            }
        } else {
            Message::OpenSeriesPage(e.path.clone())
        };
        let card = mouse_area(card)
            .on_press(msg)
            .interaction(cosmic::iced::mouse::Interaction::Pointer);
        widget::context_menu(card, Some(self.card_menu(e, continuing)))
            .on_open(Message::CardMenuOpened(e.path.clone()))
            .into()
    }

    // ── Series page ───────────────────────────────────────────────────────

    pub(super) fn view_series(&self) -> Element<'_, Message> {
        let Some(series) = &self.series_page else {
            return self.view_library();
        };
        let issues = &self.series_page_issues;
        let manga = is_manga(issues);
        // A single book or issue: its details, without a chapter list.
        let one_shot = issues.len() <= 1;

        let mut col = widget::Column::new().spacing(16).padding(super::PAGE_PADDING);
        if let Some(err) = self.error.as_deref() {
            col = col.push(error_banner(err));
        }
        if let Some(idx) = self.index_status() {
            col = col.push(idx);
        }

        // ── Header: cover + details + actions ─────────────────────────────
        let cover = self
            .series_page_covers
            .get(&0)
            .or_else(|| self.library_covers.get(&series.id));
        let cover: Element<'_, Message> = match cover {
            Some(h) => widget::image(h.clone())
                .width(Length::Fixed(THUMB_W as f32 * 0.75))
                .height(Length::Fixed(THUMB_H as f32 * 0.75))
                .content_fit(ContentFit::Cover)
                .border_radius([6.0; 4])
                .into(),
            None => placeholder_cover(
                THUMB_W as f32 * 0.75,
                THUMB_H as f32 * 0.75,
                "image-x-generic-symbolic",
            ),
        };

        let mut facts: Vec<String> = Vec::new();
        if !series.publisher.is_empty() {
            facts.push(series.publisher.clone());
        }
        match (series.year, series.end_year) {
            (Some(y), Some(e)) if e > y => facts.push(format!("{y}–{e}")),
            (Some(y), _) => facts.push(y.to_string()),
            _ => {}
        }
        if let Some(v) = series.volume {
            facts.push(fl!("volume", volume = v));
        }
        let read = issues.iter().filter(|i| i.completed).count();
        if one_shot {
            if let Some(issue) = issues.first() {
                if !issue.date().is_empty() && series.year.is_none() {
                    facts.push(crate::library::pretty_date(issue.date()));
                }
                if issue.page_count > 0 {
                    facts.push(fl!("page-count", count = issue.page_count));
                }
                if issue.completed {
                    facts.push(fl!("read"));
                } else if issue.in_progress() {
                    facts.push(fl!(
                        "page-of",
                        page = issue.last_page + 1,
                        pages = issue.page_count.max(1)
                    ));
                }
            }
        } else {
            facts.push(if manga {
                fl!("chapter-count", count = issues.len())
            } else {
                fl!("issue-count", count = issues.len())
            });
            if read > 0 {
                facts.push(fl!("read-count", count = read));
            }
        }

        let mut details = widget::Column::new()
            .spacing(8)
            .width(Length::Fill)
            .push(widget::text::title2(series.name().to_string()))
            .push(widget::text::body(facts.join("  ·  ")));
        let mut credits = widget::Column::new().spacing(4);
        for line in series.creators.lines() {
            credits = credits.push(match line.split_once(": ") {
                Some((role, names)) => labelled(role, names),
                None => widget::text::body(line).into(),
            });
        }
        if !series.genres.is_empty() {
            credits = credits.push(labelled(&fl!("genres"), &series.genres));
        }
        if !series.creators.is_empty() || !series.genres.is_empty() {
            details = details.push(credits);
        }

        if !series.display_title.is_empty() && series.display_title != series.title {
            details = details.push(widget::text::caption(fl!(
                "on-disk-as",
                name = series.title.as_str()
            )));
        }

        // Primary action: continue where you left off, or start.
        let next = next_issue(issues);
        let primary_label = match next {
            Some(i) if one_shot && i.in_progress() => fl!("continue-reading"),
            Some(i) if i.in_progress() => fl!("continue-issue", issue = i.label(manga)),
            Some(i) if read > 0 => fl!("read-issue", issue = i.label(manga)),
            Some(_) => fl!("start-reading-button"),
            None => fl!("read-again"),
        };
        let primary_idx = next.map(|i| i.idx).unwrap_or(0);
        let mut actions =
            widget::Row::new()
                .spacing(8)
                .push(
                    widget::button::suggested(primary_label).on_press(Message::OpenEntry {
                        key: series.path.clone(),
                        chapter: Some(primary_idx),
                    }),
                );
        let (mark_read, mark_unread) = if one_shot {
            (fl!("mark-read-one"), fl!("mark-unread-one"))
        } else {
            (fl!("mark-all-read"), fl!("mark-all-unread"))
        };
        if read < issues.len() {
            actions = actions
                .push(widget::button::standard(mark_read).on_press(Message::MarkSeriesRead(true)));
        }
        if read > 0 || issues.iter().any(|i| i.in_progress()) {
            actions = actions.push(
                widget::button::standard(mark_unread).on_press(Message::MarkSeriesRead(false)),
            );
        }
        // Jellyfin and OPDS items can be downloaded for reading offline: a
        // series all at once (each chapter has its own button below), a
        // one-shot on its own.
        if crate::remote::is_key(&series.path) {
            if one_shot {
                if let Some(issue) = issues.first() {
                    actions =
                        actions.push(self.one_shot_download_action(&issue.path, &series.path));
                }
            } else {
                let keys: Vec<String> = issues.iter().map(|i| i.path.clone()).collect();
                for button in self.series_download_actions(&series.path, &keys) {
                    actions = actions.push(button);
                }
            }
        }
        details = details.push(actions.wrap());

        // The description: its start, and the rest behind "More".
        let mut record = None;
        let description = match series.source.as_str() {
            "comicvine" => crate::comicvine::tidy_summary(&series.description),
            "opds" => {
                let r = crate::opds::Record::parse(&series.description);
                record = record_details(&r, true);
                r.about
            }
            _ => series.description.clone(),
        };
        let (description, notes) = split_notes(&description);
        if !description.is_empty() {
            let short = excerpt(&description, DESCRIPTION_CHARS);
            let open = self.series_description_open;
            let toggle = short.is_some().then(|| {
                widget::button::link(if open { fl!("show-less") } else { fl!("show-more") })
                    .on_press(Message::ToggleSeriesDescription)
            });
            let text = short.filter(|_| !open).unwrap_or(description);
            details = details.push(
                widget::Column::new()
                    .spacing(4)
                    .max_width(760.0)
                    .push(widget::text::body(text))
                    .push_maybe(toggle),
            );
        }
        if !notes.is_empty() {
            details = details.push(widget::text::caption(notes).width(Length::Fill));
        }
        details = details.push_maybe(record);

        let source_line = match series.source.as_str() {
            "comicvine" => fl!("matched-comicvine"),
            "anilist" => fl!("matched-anilist"),
            "opds" => fl!("metadata-from-opds"),
            _ if series.meta_status == "nomatch" => fl!("no-match-folder-name"),
            _ if series.meta_status.starts_with("error") => {
                fl!("lookup-failed", error = series.meta_status[6..].trim())
            }
            _ if self.meta_running
                && self.meta_current.as_deref() == Some(series.path.as_str()) =>
            {
                fl!("looking-up-metadata")
            }
            _ => fl!("not-looked-up"),
        };
        let mut source_row = widget::Row::new()
            .spacing(8)
            .align_y(Alignment::Center)
            .push(widget::text::caption(source_line));
        if !series.source_url.is_empty() {
            source_row = source_row.push(
                widget::button::link(fl!("view-page"))
                    .on_press(Message::OpenUrl(series.source_url.clone())),
            );
        }
        source_row = source_row.push(
            widget::button::link(if matches!(series.source.as_str(), "comicvine" | "anilist") {
                fl!("wrong-match")
            } else {
                fl!("find-match")
            })
            .on_press(Message::ToggleSeriesMatch),
        );
        details = details.push(source_row);

        // Fix-the-match controls, out of the way until asked for.
        if self.series_match_open {
            details = details.push(
                widget::Row::new()
                    .spacing(8)
                    .align_y(Alignment::Center)
                    .push(
                        widget::text_input(fl!("search-online-as"), &self.series_search_input)
                            .on_input(Message::SeriesSearchInput)
                            .on_submit(|_| Message::RematchSeries)
                            .width(Length::Fixed(260.0)),
                    )
                    .push(widget::button::standard(fl!("rematch")).on_press(Message::RematchSeries))
                    .push_maybe((!series.source.is_empty()).then(|| {
                        widget::button::text(fl!("use-folder-name")).on_press(Message::ClearSeriesMatch)
                    })),
            );
        }

        let header = widget::Row::new().spacing(24).push(cover).push(details);
        // The details and the issues scroll together, so a long description
        // never squeezes the list.
        let mut page = widget::Column::new().spacing(16).push(header);

        // ── Issue list ────────────────────────────────────────────────────
        if !one_shot {
            let mut list = widget::Column::new().spacing(4);
            for issue in issues {
                list = list.push(self.issue_row(series, issue, manga));
            }
            page = page.push(widget::divider::horizontal::default()).push(list);
        }
        // Glides like a browser: a touchpad swipe keeps its momentum.
        // Back to top floats over it, inside the gestures so that pressing it
        // stops a glide. Both layers are always there: the page would lose its
        // place if it moved in the widget tree.
        col = col.push(super::gestures::gestures(cosmic::iced::widget::stack![
            widget::scrollable(page.padding(super::SCROLLED_PADDING))
                .id(series_scroll_id())
                .on_scroll(|v| Message::SeriesScrolled(v.absolute_offset().y))
                .height(Length::Fill),
            widget::container(if self.series_offset >= BACK_TO_TOP_AFTER {
                back_to_top()
            } else {
                widget::Space::new().into()
            })
            .center_x(Length::Fill)
            .align_bottom(Length::Fill)
            .padding(16),
        ])
        .throttle(scroll_bucket));

        widget::container(col)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }

    fn issue_row<'a>(
        &'a self,
        series: &'a SeriesEntry,
        issue: &'a IssueEntry,
        manga: bool,
    ) -> Element<'a, Message> {
        let thumb: Element<'_, Message> = match self.series_page_covers.get(&issue.idx) {
            Some(h) => widget::image(h.clone())
                .width(Length::Fixed(54.0))
                .height(Length::Fixed(76.0))
                .content_fit(ContentFit::Cover)
                .border_radius([3.0; 4])
                .into(),
            None => placeholder_cover(54.0, 76.0, "image-x-generic-symbolic"),
        };

        let title_line = issue_title(issue, manga);

        let mut meta: Vec<String> = Vec::new();
        if !issue.date().is_empty() {
            meta.push(crate::library::pretty_date(issue.date()));
        }
        if issue.page_count > 0 {
            meta.push(fl!("page-count", count = issue.page_count));
        }
        // Show the file name only when it adds something: not for an
        // official title, and not for manga-tui chapter files ("Ch 3 Vol
        // none Weeb central 01J7…"), whose number and title are shown above.
        if !issue.title.is_empty()
            || issue.number.is_empty()
            || crate::naming::starts_with_chapter(&issue.name)
        {
        } else {
            meta.push(truncate(&issue.name, 60));
        }

        let status: Element<'_, Message> = if issue.completed {
            widget::text::caption(fl!("read-check")).into()
        } else if issue.in_progress() {
            widget::Column::new()
                .spacing(2)
                .width(Length::Fixed(120.0))
                .push(progress_bar(issue.fraction()))
                .push(widget::text::caption(fl!(
                    "page-of",
                    page = issue.last_page + 1,
                    pages = issue.page_count.max(1)
                )))
                .into()
        } else {
            widget::text::caption(fl!("unread")).into()
        };

        let toggle = widget::tooltip(
            widget::button::icon(icon::from_name(if issue.completed {
                "edit-undo-symbolic"
            } else {
                "object-select-symbolic"
            }))
            .on_press(Message::ToggleIssueRead(issue.id, !issue.completed)),
            widget::text(if issue.completed {
                fl!("mark-unread")
            } else {
                fl!("mark-read")
            }),
            widget::tooltip::Position::Left,
        );

        let is_current = series.last_issue_path == issue.path && !issue.completed;
        let info = widget::Column::new()
            .spacing(2)
            .width(Length::Fill)
            .push(if issue.completed {
                widget::text::body(title_line)
            } else {
                widget::text::heading(title_line)
            })
            .push_maybe((!meta.is_empty()).then(|| widget::text::caption(meta.join("  ·  "))));

        let download = crate::remote::is_key(&issue.path).then(|| {
            self.download_button(&issue.path, &series.path, widget::tooltip::Position::Left)
        });
        let row = widget::Row::new()
            .spacing(12)
            .align_y(Alignment::Center)
            .padding([6, 8])
            .push(thumb)
            .push(info)
            .push(status)
            .push_maybe(self.index_mark(&issue.path))
            .push_maybe(download)
            .push(toggle);

        let row: Element<'_, Message> = if is_current {
            widget::container(row)
                .style(tint(0.12))
                .width(Length::Fill)
                .into()
        } else {
            row.into()
        };

        let row = mouse_area(row)
            .on_press(Message::OpenEntry {
                key: series.path.clone(),
                chapter: Some(issue.idx),
            })
            .interaction(cosmic::iced::mouse::Interaction::Pointer);
        // A Jellyfin CBR without a page index: right-click to build it now.
        if self.issue_unindexed(&series.path, &issue.path) {
            let items = widget::menu::items(
                &std::collections::HashMap::new(),
                vec![widget::menu::Item::Button(
                    fl!("build-page-index"),
                    None,
                    super::rar_index::IssueAction::BuildIndex,
                )],
            );
            widget::context_menu(row, Some(items))
                .on_open(Message::IssueMenuOpened(issue.path.clone()))
                .into()
        } else {
            row.into()
        }
    }
}

/// The issue to suggest next: the in-progress one, else the first unread
/// after the last read one, else the first unread at all.
pub(super) fn next_issue(issues: &[IssueEntry]) -> Option<&IssueEntry> {
    if let Some(i) = issues
        .iter()
        .filter(|i| i.in_progress())
        .max_by_key(|i| i.last_read_at)
    {
        return Some(i);
    }
    let last_read = issues
        .iter()
        .filter(|i| i.completed)
        .max_by_key(|i| (i.last_read_at, i.idx));
    if let Some(lr) = last_read {
        if let Some(n) = issues.iter().find(|i| i.idx > lr.idx && !i.completed) {
            return Some(n);
        }
    }
    issues.iter().find(|i| !i.completed)
}

/// Whether the issues are named like manga chapters ("Ch. 3").
pub(super) fn is_manga(issues: &[IssueEntry]) -> bool {
    issues.iter().any(|i| {
        let n = i.name.to_ascii_lowercase();
        n.starts_with("ch") || n.contains("chapter")
    })
}

/// "Ch. 12  —  The Title", or the file name when there's no number.
pub(super) fn issue_title(issue: &IssueEntry, manga: bool) -> String {
    let heading = issue.heading();
    if heading.is_empty() || issue.number.is_empty() {
        if issue.number.is_empty() {
            issue.name.clone()
        } else {
            issue.label(manga)
        }
    } else {
        format!("{}  —  {}", issue.label(manga), heading)
    }
}

fn is_remote(e: &SeriesEntry) -> bool {
    crate::remote::is_key(&e.library_root) || crate::remote::is_key(&e.path)
}

const ALL_ICON: &[u8] = include_bytes!("../../res/icons/ui/all.svg");
const LOCAL_ICON: &[u8] = include_bytes!("../../res/icons/ui/local.svg");
const JELLYFIN_ICON: &[u8] = include_bytes!("../../res/icons/ui/jellyfin.svg");
const OPDS_ICON: &[u8] = include_bytes!("../../res/icons/ui/opds.svg");
const WIKIPEDIA_ICON: &[u8] = include_bytes!("../../res/icons/ui/wikipedia.svg");
const FANDOM_ICON: &[u8] = include_bytes!("../../res/icons/ui/fandom.svg");
const TO_TOP: &[u8] = include_bytes!("../../res/icons/ui/to-top.svg");
const CHEVRON_DOWN: &[u8] = include_bytes!("../../res/icons/ui/chevron-down.svg");
const CHECK: &[u8] = include_bytes!("../../res/icons/ui/check.svg");
const BOLT: &[u8] = include_bytes!("../../res/icons/ui/bolt.svg");
const FIT_WIDTH: &[u8] = include_bytes!("../../res/icons/ui/fit-width.svg");
const LTR_ICON: &[u8] = include_bytes!("../../res/icons/ui/ltr.svg");
const RTL_ICON: &[u8] = include_bytes!("../../res/icons/ui/rtl.svg");

/// The button floating over a long chapter list. Scrolling with the pointer
/// on it moves the page, as anywhere else on it.
fn back_to_top<'a>() -> Element<'a, Message> {
    use cosmic::iced::mouse::ScrollDelta;
    // The theme's button is see-through, and the list is right behind it.
    let button = widget::container(
        widget::button::standard(fl!("back-to-top"))
            .leading_icon(ui_icon(TO_TOP))
            .on_press(Message::SeriesToTop),
    )
    .style(|theme: &cosmic::Theme| {
        let mut bg: Color = theme.cosmic().bg_color().into();
        bg.a = 1.0;
        widget::container::Style {
            background: Some(Background::Color(bg)),
            border: cosmic::iced::Border {
                radius: theme.cosmic().corner_radii.radius_xl.into(),
                ..Default::default()
            },
            ..Default::default()
        }
    });
    cosmic::iced::widget::mouse_area(button)
        .on_scroll(|delta| {
            Message::SeriesScrollBy(match delta {
                // `gestures` hands scrolling on in pixels. Half, because
                // iced's mouse_area reports every scroll twice.
                ScrollDelta::Pixels { y, .. } | ScrollDelta::Lines { y, .. } => -y / 2.0,
            })
        })
        .into()
}

/// A single-colour icon of ours, drawn in the theme's text colour.
fn ui_icon(svg: &'static [u8]) -> widget::icon::Handle {
    let mut handle = widget::icon::from_svg_bytes(svg);
    handle.symbolic = true;
    handle
}

/// Fit to Width in the reader's header: arrows out to a frame's sides.
pub(super) fn fit_width_icon() -> widget::icon::Handle {
    ui_icon(FIT_WIDTH)
}

/// Left-to-right reading direction indicator in the reader's header.
pub(super) fn ltr_icon() -> widget::icon::Handle {
    ui_icon(LTR_ICON)
}

/// Right-to-left (manga) reading direction indicator in the reader's header.
pub(super) fn rtl_icon() -> widget::icon::Handle {
    ui_icon(RTL_ICON)
}

/// A lightning bolt (battery charging), in the theme's text colour.
pub(super) fn bolt_icon() -> widget::icon::Handle {
    ui_icon(BOLT)
}

/// The Jellyfin logo, in the theme's text colour.
pub(super) fn jellyfin_icon() -> widget::icon::Handle {
    ui_icon(JELLYFIN_ICON)
}

/// A book with a feed's waves: a catalog on the network (OPDS has no
/// logo of its own).
pub(super) fn opds_icon() -> widget::icon::Handle {
    ui_icon(OPDS_ICON)
}

/// A globe: Wikipedia, the encyclopedia of the world. (Wikipedia's own
/// puzzle globe and "W" are Wikimedia's trademarks, so the app has its own.)
pub(super) fn wikipedia_icon() -> widget::icon::Handle {
    ui_icon(WIKIPEDIA_ICON)
}

fn source_icon(src: LibrarySource) -> widget::icon::Handle {
    match src {
        LibrarySource::All => ui_icon(ALL_ICON),
        LibrarySource::Local => ui_icon(LOCAL_ICON),
        LibrarySource::Jellyfin => jellyfin_icon(),
        LibrarySource::Opds => opds_icon(),
        LibrarySource::Wikipedia => wikipedia_icon(),
        LibrarySource::Fandom => ui_icon(FANDOM_ICON),
    }
}

#[cfg(test)]
mod tests {
    use super::{excerpt, split_notes};

    #[test]
    fn notes_are_split_off_the_description() {
        let (text, notes) =
            split_notes("It changes everything. (Source: Kodansha USA) Note: Includes two extra chapters.");
        assert_eq!(text, "It changes everything.");
        assert_eq!(notes, "Source: Kodansha USA  ·  Note: Includes two extra chapters.");

        assert_eq!(split_notes("One. (Source: Viz)"), ("One.".into(), "Source: Viz".into()));
        for whole in ["No source here.", "One. (Source: Viz) Two.", "One. (Source: Viz", ""] {
            assert_eq!(split_notes(whole), (whole.to_string(), String::new()));
        }
    }

    #[test]
    fn excerpts_end_between_words() {
        assert_eq!(excerpt("short enough", 20), None);
        assert_eq!(excerpt("the quick brown fox, jumps over the dog", 21).as_deref(), Some("the quick brown fox…"));
    }
}
