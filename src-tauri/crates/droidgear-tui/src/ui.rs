use crate::app;
use droidgear_core::claude;
use ratatui::{
    layout::{Constraint, Direction, Layout, Position, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, List, ListItem, ListState, Padding, Paragraph, Wrap},
    Frame,
};
use std::sync::OnceLock;

#[derive(Debug, Clone, Copy)]
struct Theme {
    border: Color,
    title: Color,
    key: Color,
    dim: Color,
    selection_bg: Color,
    selection_fg: Color,
    selection_mod: Modifier,
    success: Color,
    error: Color,
    warning: Color,
    modal_bg: Color,
}

impl Theme {
    fn plain() -> Self {
        Self {
            border: Color::Reset,
            title: Color::Reset,
            key: Color::Reset,
            dim: Color::Reset,
            selection_bg: Color::Reset,
            selection_fg: Color::Reset,
            selection_mod: Modifier::REVERSED,
            success: Color::Reset,
            error: Color::Reset,
            warning: Color::Reset,
            modal_bg: Color::Reset,
        }
    }

    fn nord() -> Self {
        // Inspired by the Nord palette (similar vibe to many “modern” TUIs like lazygit).
        let nord0 = Color::Rgb(0x2e, 0x34, 0x40);
        let nord3 = Color::Rgb(0x4c, 0x56, 0x6a);
        let nord6 = Color::Rgb(0xec, 0xef, 0xf4);
        let nord8 = Color::Rgb(0x88, 0xc0, 0xd0);
        let nord9 = Color::Rgb(0x81, 0xa1, 0xc1);
        let nord10 = Color::Rgb(0x5e, 0x81, 0xac);
        let nord11 = Color::Rgb(0xbf, 0x61, 0x6a);
        let nord13 = Color::Rgb(0xeb, 0xcb, 0x8b);
        let nord14 = Color::Rgb(0xa3, 0xbe, 0x8c);

        Self {
            border: nord3,
            title: nord8,
            key: nord9,
            dim: nord3,
            selection_bg: nord10,
            selection_fg: nord6,
            selection_mod: Modifier::BOLD,
            success: nord14,
            error: nord11,
            warning: nord13,
            modal_bg: nord0,
        }
    }

    fn opencode() -> Self {
        // A more vibrant, high-contrast palette inspired by modern TUIs.
        // Designed to make keys, selections, and “needs attention” values pop.
        let bg = Color::Rgb(0x0b, 0x0f, 0x19); // deep navy
        let slate = Color::Rgb(0x3b, 0x42, 0x5a);
        let cyan = Color::Rgb(0x22, 0xd3, 0xee);
        let violet = Color::Rgb(0x8b, 0x5c, 0xf6);
        let fuchsia = Color::Rgb(0xe8, 0x79, 0xf9);
        let amber = Color::Rgb(0xf5, 0x9e, 0x0b);
        let fg = Color::Rgb(0xf8, 0xfa, 0xfc);

        let green = Color::Rgb(0x22, 0xc5, 0x5e);
        let rose = Color::Rgb(0xfb, 0x71, 0x85);

        Self {
            border: slate,
            title: cyan,
            key: fuchsia,
            dim: Color::Rgb(0x6b, 0x72, 0x80),
            selection_bg: violet,
            selection_fg: fg,
            selection_mod: Modifier::BOLD,
            success: green,
            error: rose,
            warning: amber,
            modal_bg: bg,
        }
    }

    fn border_style(&self) -> Style {
        Style::default().fg(self.border)
    }

    fn title_style(&self) -> Style {
        Style::default().fg(self.title).add_modifier(Modifier::BOLD)
    }

    fn inactive_title_style(&self) -> Style {
        Style::default().fg(self.dim).add_modifier(Modifier::BOLD)
    }

    fn key_style(&self) -> Style {
        Style::default().fg(self.key).add_modifier(Modifier::BOLD)
    }

    fn dim_style(&self) -> Style {
        Style::default().fg(self.dim)
    }

    fn placeholder_style(&self) -> Style {
        self.dim_style().add_modifier(Modifier::DIM)
    }

    fn selected_style(&self) -> Style {
        Style::default()
            .fg(self.selection_fg)
            .bg(self.selection_bg)
            .add_modifier(self.selection_mod)
    }

    fn selected_row_style(&self) -> Style {
        Style::default()
            .bg(self.selection_bg)
            .add_modifier(self.selection_mod)
    }

    fn focused_border_style(&self) -> Style {
        Style::default().fg(self.title)
    }

    fn success_fg_style(&self) -> Style {
        Style::default()
            .fg(self.success)
            .add_modifier(Modifier::BOLD)
    }

    fn success_style(&self) -> Style {
        Style::default()
            .fg(self.success)
            .add_modifier(Modifier::BOLD)
    }

    fn error_style(&self) -> Style {
        Style::default().fg(self.error).add_modifier(Modifier::BOLD)
    }

    fn warning_fg_style(&self) -> Style {
        Style::default()
            .fg(self.warning)
            .add_modifier(Modifier::BOLD)
    }

    fn warning_style(&self) -> Style {
        Style::default()
            .fg(self.warning)
            .add_modifier(Modifier::BOLD)
    }

    fn modal_style(&self) -> Style {
        Style::default().bg(self.modal_bg)
    }
}

fn theme() -> &'static Theme {
    static THEME: OnceLock<Theme> = OnceLock::new();
    THEME.get_or_init(|| {
        let term = std::env::var("TERM").unwrap_or_default();
        let no_color = std::env::var_os("NO_COLOR").is_some() || term == "dumb";
        if no_color {
            return Theme::plain();
        }

        match std::env::var("DROIDGEAR_TUI_THEME").ok().as_deref() {
            Some("plain") | Some("none") | Some("no-color") => Theme::plain(),
            Some("nord") => Theme::nord(),
            Some("opencode") | Some("default") | None => Theme::opencode(),
            Some(_) => Theme::opencode(),
        }
    })
}

fn block<'a>(title: impl Into<ratatui::widgets::block::Title<'a>>) -> Block<'a> {
    let t = theme();
    Block::default()
        .borders(Borders::ALL)
        .padding(Padding::horizontal(1))
        .title(title)
        .border_style(t.border_style())
        .title_style(t.title_style())
}

fn block_focus<'a>(
    title: impl Into<ratatui::widgets::block::Title<'a>>,
    focused: bool,
) -> Block<'a> {
    let t = theme();
    if focused {
        block(title)
            .border_style(t.focused_border_style())
            .title_style(t.title_style())
    } else {
        block(title).title_style(t.inactive_title_style())
    }
}

fn help_block() -> Block<'static> {
    Block::default()
        .borders(Borders::NONE)
        .padding(Padding::horizontal(1))
}

fn help_line(text: &str) -> Line<'static> {
    let t = theme();
    let mut spans: Vec<Span<'static>> = Vec::new();
    for (i, seg) in text
        .split("  ")
        .filter(|s| !s.trim().is_empty())
        .enumerate()
    {
        if i > 0 {
            spans.push(Span::raw("  "));
        }
        if let Some((keys, desc)) = seg.split_once(':') {
            spans.push(Span::styled(keys.trim().to_string(), t.key_style()));
            spans.push(Span::raw(": "));
            spans.push(Span::raw(desc.trim().to_string()));
        } else {
            spans.push(Span::raw(seg.to_string()));
        }
    }
    Line::from(spans)
}

fn hint_line(text: &str) -> Line<'static> {
    let t = theme();
    let mut spans: Vec<Span<'static>> = Vec::new();
    for (i, seg) in text
        .split("  ")
        .filter(|s| !s.trim().is_empty())
        .enumerate()
    {
        if i > 0 {
            spans.push(Span::styled("  ".to_string(), t.dim_style()));
        }
        if let Some((keys, desc)) = seg.split_once(':') {
            spans.push(Span::styled(keys.trim().to_string(), t.key_style()));
            spans.push(Span::styled(": ".to_string(), t.dim_style()));
            spans.push(Span::styled(desc.trim().to_string(), t.dim_style()));
        } else {
            spans.push(Span::styled(seg.to_string(), t.dim_style()));
        }
    }
    Line::from(spans)
}

fn help_paragraph(text: &str) -> Paragraph<'static> {
    let t = theme();
    Paragraph::new(vec![help_line(text)])
        .style(t.dim_style())
        .block(help_block())
        .wrap(Wrap { trim: true })
}

fn byte_index_for_char(value: &str, char_idx: usize) -> usize {
    value
        .char_indices()
        .nth(char_idx)
        .map(|(i, _)| i)
        .unwrap_or(value.len())
}

fn not_set_if_blank(value: &str) -> String {
    if value.trim().is_empty() {
        "(not set)".to_string()
    } else {
        value.to_string()
    }
}

fn is_placeholder_value(value: &str) -> bool {
    let v = value.trim();
    v.is_empty() || v == "-" || (v.starts_with('(') && v.ends_with(')'))
}

fn value_style_for(value: &str) -> Style {
    let t = theme();
    let v_raw = value.trim();
    let v = v_raw.to_ascii_lowercase();
    match v.as_str() {
        "yes" | "on" | "enabled" => t.success_fg_style(),
        "no" | "off" | "disabled" => t.warning_fg_style(),
        "(not set)" | "(unset)" | "(missing)" => t.warning_style(),
        _ if is_placeholder_value(value) => t.placeholder_style(),
        _ => Style::default(),
    }
}

fn field_line_custom(
    label: &str,
    value: &str,
    label_width: usize,
    custom_value_style: Option<Style>,
) -> Line<'static> {
    let t = theme();
    Line::from(vec![
        Span::styled(
            format!("{label:>label_width$}:", label_width = label_width),
            t.dim_style(),
        ),
        Span::raw(" "),
        Span::styled(
            value.to_string(),
            custom_value_style.unwrap_or_else(|| value_style_for(value)),
        ),
    ])
}

fn field_line(label: &str, value: &str, label_width: usize) -> Line<'static> {
    field_line_custom(label, value, label_width, None)
}

fn render_list(frame: &mut Frame, list: List<'_>, area: Rect, selected: Option<usize>) {
    let mut state = ListState::default();
    state.select(selected);
    frame.render_stateful_widget(list, area, &mut state);
}

pub fn draw(frame: &mut Frame, app: &app::App) {
    let area = frame.area();
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(18), Constraint::Min(0)].as_ref())
        .split(area);

    draw_nav(frame, app, chunks[0]);
    draw_main(frame, app, chunks[1]);

    if app.modal.is_some() {
        draw_modal(frame, app);
    }
    // Error toasts stay visible over a dialog: invalid values keep the input
    // open so the rejection must be readable while it is still on screen.
    if let Some(toast) = app.toast.as_ref() {
        if app.modal.is_none() || toast.is_error {
            draw_toast(frame, toast);
        }
    }
}

fn draw_nav(frame: &mut Frame, app: &app::App, area: Rect) {
    let t = theme();
    let groups = app.ordered_nav_groups();
    let mut items: Vec<ListItem> = Vec::new();
    // Rendered list row for each group: separators shift rows, but the
    // selection (nav_index) indexes groups, so map group -> rendered row.
    let mut rendered: Vec<usize> = Vec::with_capacity(groups.len());
    for (i, group) in groups.iter().enumerate() {
        let is_fav = !group.system && app.is_favorite_agent(group.id);
        let prev_is_fav = i > 0 && !groups[i - 1].system && app.is_favorite_agent(groups[i - 1].id);

        // Subtle divider between pinned favorite coding agents and the rest.
        if !group.system && !is_fav && prev_is_fav {
            items.push(ListItem::new(Line::from(Span::styled(
                "┄".repeat(area.width.saturating_sub(2) as usize),
                t.dim_style(),
            ))));
        }

        // Separator before the first system group (global features such as
        // Channels and Paths, set apart from the tool groups).
        if group.system && i > 0 && !groups[i - 1].system {
            items.push(ListItem::new(Line::from(Span::styled(
                "─".repeat(area.width.saturating_sub(2) as usize),
                t.dim_style(),
            ))));
        }
        rendered.push(items.len());
        let label = if group.items.len() > 1 {
            format!("{} ({})", group.label, group.items.len())
        } else {
            group.label.to_string()
        };
        let line = if is_fav {
            Line::from(vec![
                Span::styled("★ ", t.warning_fg_style()),
                Span::raw(label),
            ])
        } else {
            Line::from(label)
        };
        items.push(ListItem::new(line));
    }

    let on_nav = app.screen == app::Screen::Main || app.screen == app::Screen::FeatureList;
    let selected = on_nav.then(|| rendered.get(app.nav_index).copied().unwrap_or(0));
    let list = List::new(items)
        .block(block("DroidGear"))
        .highlight_style(t.selected_row_style());
    render_list(frame, list, area, selected);
}

fn draw_main(frame: &mut Frame, app: &app::App, area: Rect) {
    match app.screen {
        app::Screen::Main => draw_home(frame, area),
        app::Screen::FeatureList => draw_feature_list(frame, app, area),
        app::Screen::Paths => draw_paths(frame, app, area),
        app::Screen::DroidSettingsFiles => draw_droid_settings_files(frame, app, area),
        app::Screen::TrustedFolders => draw_trusted_folders(frame, app, area),
        app::Screen::Factory => draw_factory(frame, app, area),
        app::Screen::FactoryModel => draw_factory_model(frame, app, area),
        app::Screen::Mcp => draw_mcp(frame, app, area),
        app::Screen::McpServer => draw_mcp_server(frame, app, area),
        app::Screen::McpArgs => draw_mcp_args(frame, app, area),
        app::Screen::McpKeyValues => draw_mcp_key_values(frame, app, area),
        app::Screen::ClaudeSettings => draw_claude_settings_files(frame, app, area),
        app::Screen::ClaudeSettingsDetail => draw_claude_settings_detail(frame, app, area),
        app::Screen::Codex => draw_codex_profiles(frame, app, area),
        app::Screen::CodexProfile => draw_codex_profile(frame, app, area),
        app::Screen::CodexProvider => draw_codex_provider(frame, app, area),
        app::Screen::OpenCode => draw_opencode_profiles(frame, app, area),
        app::Screen::OpenCodeProfile => draw_opencode_profile(frame, app, area),
        app::Screen::OpenCodeProvider => draw_opencode_provider(frame, app, area),
        app::Screen::OpenCodeModel => draw_opencode_model(frame, app, area),
        app::Screen::OpenClaw => draw_openclaw_profiles(frame, app, area),
        app::Screen::OpenClawProfile => draw_openclaw_profile(frame, app, area),
        app::Screen::OpenClawProvider => draw_openclaw_provider(frame, app, area),
        app::Screen::OpenClawModel => draw_openclaw_model(frame, app, area),
        app::Screen::OpenClawHelpers => draw_openclaw_helpers(frame, app, area),
        app::Screen::OpenClawSubagents => draw_openclaw_subagents(frame, app, area),
        app::Screen::OpenClawSubagentDetail => draw_openclaw_subagent_detail(frame, app, area),
        app::Screen::Pi => draw_pi_profiles(frame, app, area),
        app::Screen::PiSubscriptions => draw_pi_subscriptions(frame, app, area),
        app::Screen::PiProfile => draw_pi_profile(frame, app, area),
        app::Screen::PiProvider => draw_pi_provider(frame, app, area),
        app::Screen::PiModel => draw_pi_model(frame, app, area),
        app::Screen::Omp => draw_omp_profiles(frame, app, area),
        app::Screen::OmpProfile => draw_omp_profile(frame, app, area),
        app::Screen::OmpProviders => draw_omp_providers(frame, app, area),
        app::Screen::OmpProvider => draw_omp_provider(frame, app, area),
        app::Screen::OmpSessions => draw_omp_sessions(frame, app, area),
        app::Screen::DshDesktop | app::Screen::DshWeb => draw_dsh_providers(frame, app, area),
        app::Screen::DshProvider => draw_dsh_provider(frame, app, area),
        app::Screen::DshModel => draw_dsh_model(frame, app, area),
        app::Screen::DshConfig => draw_dsh_config(frame, app, area),
        app::Screen::DshSessions => draw_dsh_sessions(frame, app, area),
        app::Screen::Hermes => draw_hermes_profiles(frame, app, area),
        app::Screen::HermesProfile => draw_hermes_profile(frame, app, area),
        app::Screen::HermesProvider => draw_hermes_provider(frame, app, area),
        app::Screen::HermesSessions => draw_hermes_sessions(frame, app, area),
        app::Screen::Sessions => draw_sessions(frame, app, area),
        app::Screen::CodexSessions => draw_codex_sessions(frame, app, area),
        app::Screen::Copilot => draw_copilot_profiles(frame, app, area),
        app::Screen::PiSessions => draw_pi_sessions(frame, app, area),
        app::Screen::Minimax => draw_minimax_providers(frame, app, area),
        app::Screen::MinimaxProvider => draw_minimax_provider(frame, app, area),
        app::Screen::MinimaxModel => draw_minimax_model(frame, app, area),
        app::Screen::MinimaxRuntime => draw_minimax_runtime(frame, app, area),
        app::Screen::MinimaxSessions => draw_minimax_sessions(frame, app, area),
        app::Screen::MinimaxCli => draw_minimax_cli(frame, app, area),
        app::Screen::AntigravityConfig => draw_antigravity_config(frame, app, area),
        app::Screen::AntigravityDesktop => draw_antigravity_desktop(frame, app, area),
        app::Screen::AntigravityWorkspaces => draw_antigravity_workspaces(frame, app, area),
        app::Screen::AntigravityPermissions => draw_antigravity_permissions(frame, app, area),
        app::Screen::AntigravityMcp => draw_antigravity_mcp(frame, app, area),
        app::Screen::AntigravitySessions => draw_antigravity_sessions(frame, app, area),
        app::Screen::AntigravityCli => draw_antigravity_cli(frame, app, area),
        app::Screen::Specs => draw_specs(frame, app, area),
        app::Screen::Channels => draw_channels(frame, app, area),
        app::Screen::ChannelsEdit => draw_channels_edit(frame, app, area),
        app::Screen::Missions => draw_missions(frame, app, area),
        app::Screen::FactoryAuth => draw_factory_auth(frame, app, area),
        app::Screen::CodexAuth => draw_codex_auth(frame, app, area),
        app::Screen::SessionExport => draw_session_export(frame, app, area),
        app::Screen::SessionBatchExport => draw_session_batch_export(frame, app, area),
    }
}

fn draw_home(frame: &mut Frame, area: Rect) {
    let text = vec![
        help_line("Enter: open group"),
        help_line("f: toggle favorite"),
        help_line("s: module picker"),
        help_line("Up/Down: navigate"),
        help_line("q: quit"),
    ];
    let p = Paragraph::new(text)
        .block(block("Home"))
        .wrap(Wrap { trim: true });
    frame.render_widget(p, area);
}

fn draw_feature_list(frame: &mut Frame, app: &app::App, area: Rect) {
    let t = theme();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(2)].as_ref())
        .split(area);

    let ordered_groups = app.ordered_nav_groups();
    let Some(group) = ordered_groups.get(app.nav_index).copied() else {
        let p = Paragraph::new(vec![Line::from(Span::styled(
            "No group selected",
            t.warning_style(),
        ))])
        .block(block("Features"))
        .wrap(Wrap { trim: true });
        frame.render_widget(p, chunks[0]);
        frame.render_widget(help_paragraph("q/Esc: back"), chunks[1]);
        return;
    };

    let mut items: Vec<ListItem> = Vec::new();
    for (i, (feature, _)) in group.items.iter().enumerate() {
        let marker = if i == app.feature_index { "▸ " } else { "  " };
        items.push(ListItem::new(Line::from(format!("{marker}{feature}"))));
    }

    let list = List::new(items)
        .block(block(group.label))
        .highlight_style(t.selected_row_style());
    render_list(frame, list, chunks[0], Some(app.feature_index));

    let help = help_paragraph("Up/Down: select  Enter: open  s: picker  q/Esc: back");
    frame.render_widget(help, chunks[1]);
}

/// Block title for a screen in a multi-item nav group, e.g. "Droid ▸ Models".
/// Screens without a crumb keep their original title.
fn crumb_title(app: &app::App, original: &str) -> String {
    match app::App::feature_crumb(app.screen) {
        Some((group, feature)) => format!("{group} ▸ {feature}"),
        None => original.to_string(),
    }
}

fn draw_paths(frame: &mut Frame, app: &app::App, area: Rect) {
    let t = theme();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(2)].as_ref())
        .split(area);

    let mut lines: Vec<Line> = Vec::new();
    if let Some(paths) = app.paths.as_ref() {
        let entries = [
            &paths.factory,
            &paths.opencode,
            &paths.opencode_auth,
            &paths.codex,
            &paths.claude,
            &paths.openclaw,
            &paths.hermes,
            &paths.antigravity,
        ];
        for (i, p) in entries.iter().enumerate() {
            let selected = i == app.paths_index;
            let default_tag = if p.is_default { "default" } else { "custom" };
            let key_style = if selected {
                t.selected_style()
            } else {
                t.dim_style()
            };
            let path_style = if selected {
                t.selected_style()
            } else {
                Style::default()
            };
            let tag_style = if selected {
                t.selected_style()
            } else if p.is_default {
                t.placeholder_style()
            } else {
                t.key_style()
            };
            lines.push(Line::from(vec![
                Span::styled(format!("{:>10}: ", p.key), key_style),
                Span::styled(p.path.clone(), path_style),
                Span::styled(format!("  [{default_tag}]"), tag_style),
            ]));
        }
    } else {
        lines.push(Line::from(Span::styled(
            "Failed to load paths",
            t.error_style(),
        )));
    }

    let p = Paragraph::new(lines)
        .block(block("Paths"))
        .wrap(Wrap { trim: false });
    frame.render_widget(p, chunks[0]);

    let help = help_paragraph("Enter/e: edit  x: reset  r: refresh  q/Esc: back");
    frame.render_widget(help, chunks[1]);
}

fn draw_droid_settings_files(frame: &mut Frame, app: &app::App, area: Rect) {
    let t = theme();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(2)].as_ref())
        .split(area);

    let mut lines: Vec<Line> = Vec::new();
    for (i, file) in app.droid_settings_files.iter().enumerate() {
        let selected = i == app.droid_settings_files_index;
        let style = if selected {
            t.selected_style()
        } else {
            Style::default()
        };
        let tag = if file.is_active { " [active]" } else { "" };
        let kind = if file.is_global { "Global " } else { "Custom " };
        let full_path = if file.exists {
            file.path.clone()
        } else {
            format!("{} (not found)", file.path)
        };
        lines.push(Line::from(vec![
            Span::styled(
                kind,
                if selected {
                    t.selected_style()
                } else {
                    t.key_style()
                },
            ),
            Span::styled(format!("{}{}", file.name, tag), style),
            Span::styled(
                format!("  {}", full_path),
                if selected {
                    t.selected_style()
                } else {
                    t.dim_style()
                },
            ),
        ]));
    }

    if app.droid_settings_files.is_empty() {
        lines.push(Line::from(Span::styled(
            "No settings files found",
            t.error_style(),
        )));
    }

    let p = Paragraph::new(lines)
        .block(block(crumb_title(app, "Droid Settings Files")))
        .wrap(Wrap { trim: false });
    frame.render_widget(p, chunks[0]);

    let help = help_paragraph("Enter: set active  i: link local JSON  r: refresh  q/Esc: back");
    frame.render_widget(help, chunks[1]);
}

fn draw_trusted_folders(frame: &mut Frame, app: &app::App, area: Rect) {
    let t = theme();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(2)].as_ref())
        .split(area);

    let mut lines: Vec<Line> = Vec::new();
    if app.trusted_folders.is_empty() {
        lines.push(Line::from(Span::styled(
            "No trusted folders",
            t.dim_style(),
        )));
    } else {
        for (index, folder) in app.trusted_folders.iter().enumerate() {
            let selected = index == app.trusted_folders_index;
            let marked = app.trusted_folders_selected.contains(&folder.path);
            let style = if selected {
                t.selected_style()
            } else {
                Style::default()
            };
            lines.push(Line::from(vec![
                Span::styled(if selected { "▸ " } else { "  " }, style),
                Span::styled(if marked { "[x] " } else { "[ ] " }, style),
                Span::styled(folder.path.clone(), style),
                Span::styled(
                    format!("  [{}]", folder.trusted_at),
                    if selected { style } else { t.dim_style() },
                ),
            ]));
        }
    }

    let paragraph = Paragraph::new(lines)
        .block(block(crumb_title(app, "Trusted Folders")))
        .wrap(Wrap { trim: false });
    frame.render_widget(paragraph, chunks[0]);

    let selected_count = app.trusted_folders_selected.len();
    let help = help_paragraph(&format!(
        "a: add  Space: mark  A: select/clear all  d/x: remove ({selected_count})  r: refresh  q/Esc: back"
    ));
    frame.render_widget(help, chunks[1]);
}

fn draw_factory(frame: &mut Frame, app: &app::App, area: Rect) {
    let t = theme();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(2)].as_ref())
        .split(area);

    let mut items: Vec<ListItem> = Vec::new();
    for (i, m) in app.custom_models.iter().enumerate() {
        let selected = i == app.factory_models_index;
        let name = m
            .display_name
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(&m.model);
        let id =
            m.id.as_deref()
                .filter(|s| !s.trim().is_empty())
                .unwrap_or("-");
        let is_default = app
            .factory_default_model_id
            .as_deref()
            .is_some_and(|d| d == id);
        let is_favorite = app.model_favorites.iter().any(|favorite| favorite == id);
        if selected {
            let default_tag = if is_default { " *" } else { "" };
            let favorite_tag = if is_favorite { " ♥" } else { "" };
            items.push(ListItem::new(Line::from(format!(
                "{name}  ({id}){default_tag}{favorite_tag}"
            ))));
        } else {
            let mut spans = Vec::new();
            spans.push(Span::raw(name.to_string()));
            spans.push(Span::raw("  "));
            spans.push(Span::styled(format!("({id})"), t.dim_style()));
            if is_default {
                spans.push(Span::styled(" *".to_string(), t.success_style()));
            }
            if is_favorite {
                spans.push(Span::styled(" ♥".to_string(), t.success_style()));
            }
            items.push(ListItem::new(Line::from(spans)));
        }
    }

    if items.is_empty() {
        items.push(ListItem::new(Line::from(Span::styled(
            "No custom models",
            t.placeholder_style(),
        ))));
    }

    let crumb = app::App::feature_crumb(app.screen)
        .map(|(group, feature)| format!("{group} ▸ {feature}"))
        .unwrap_or_else(|| "Factory".to_string());
    let title = match app.factory_default_model_id.as_deref() {
        Some(id) => format!("{crumb} (default model: {id})"),
        None => format!("{crumb} (default model: -)"),
    };

    let selected = (!app.custom_models.is_empty()).then_some(app.factory_models_index);
    let list = List::new(items)
        .block(block(title))
        .highlight_style(t.selected_row_style());
    render_list(frame, list, chunks[0], selected);

    let help = help_paragraph(
        "Up/Down: select  Enter/e: open  n: new  c: copy  x: delete  d: set default  f: favorite  F: manage favorites  E: raw edit  r: refresh  q/Esc: back",
    );
    frame.render_widget(help, chunks[1]);
}

fn draw_factory_model(frame: &mut Frame, app: &app::App, area: Rect) {
    let t = theme();
    let Some(draft) = app.factory_draft.as_ref() else {
        let p = Paragraph::new(vec![Line::from(Span::styled(
            "No model loaded",
            t.warning_style(),
        ))])
        .block(block("Factory Model"))
        .wrap(Wrap { trim: true });
        frame.render_widget(p, area);
        return;
    };

    let provider = match draft.provider {
        droidgear_core::factory_settings::Provider::Anthropic => "anthropic",
        droidgear_core::factory_settings::Provider::Openai => "openai",
        droidgear_core::factory_settings::Provider::GenericChatCompletionApi => {
            "generic-chat-completion-api"
        }
    };
    let api_key_set = !draft.api_key.trim().is_empty();
    let max_tokens = draft
        .max_output_tokens
        .map(|v| v.to_string())
        .unwrap_or_else(|| "(default)".to_string());
    let no_image_support = draft.no_image_support.unwrap_or(false);
    let display_name = draft.display_name.clone().unwrap_or_default();

    let title = if draft.model.trim().is_empty() {
        "Factory Model: (new)".to_string()
    } else {
        format!("Factory Model: {}", draft.model)
    };

    let fields: Vec<(&str, String)> = vec![
        ("Provider", provider.to_string()),
        ("Base URL", draft.base_url.clone()),
        (
            "API Key",
            if api_key_set {
                "********".to_string()
            } else {
                "(not set)".to_string()
            },
        ),
        ("Model", not_set_if_blank(&draft.model)),
        (
            "Display Name",
            if display_name.trim().is_empty() {
                "(none)".to_string()
            } else {
                display_name
            },
        ),
        ("Max Output Tokens", max_tokens),
        (
            "No Image Support",
            if no_image_support {
                "yes".to_string()
            } else {
                "no".to_string()
            },
        ),
        ("Reasoning Effort", {
            let args = draft.extra_args.as_ref();
            let reasoning = args
                .and_then(|m| m.get("reasoning"))
                .and_then(|v| v.as_object())
                .and_then(|o| o.get("effort"))
                .and_then(|v| v.as_str());
            let reasoning_effort = args
                .and_then(|m| m.get("reasoning_effort"))
                .and_then(|v| v.as_str());
            let thinking_disabled = args
                .and_then(|m| m.get("thinking"))
                .and_then(|v| v.as_object())
                .and_then(|o| o.get("type"))
                .and_then(|v| v.as_str())
                == Some("disabled");
            match (reasoning, reasoning_effort, thinking_disabled) {
                (Some(e), _, _) => e.to_string(),
                (_, Some(e), _) => e.to_string(),
                (_, _, true) => "none".to_string(),
                _ => "(none)".to_string(),
            }
        }),
        (
            "Reasoning Format",
            if draft
                .extra_args
                .as_ref()
                .map(|m| m.contains_key("reasoning_effort") || m.contains_key("thinking"))
                .unwrap_or(false)
            {
                "thinking".to_string()
            } else {
                "reasoning".to_string()
            },
        ),
        (
            "Extra Args",
            draft
                .extra_args
                .as_ref()
                .map(|m| {
                    if m.is_empty() {
                        "(none)".to_string()
                    } else {
                        format!("{} entries", m.len())
                    }
                })
                .unwrap_or_else(|| "(none)".to_string()),
        ),
        (
            "Extra Headers",
            draft
                .extra_headers
                .as_ref()
                .map(|m| {
                    if m.is_empty() {
                        "(none)".to_string()
                    } else {
                        format!("{} entries", m.len())
                    }
                })
                .unwrap_or_else(|| "(none)".to_string()),
        ),
    ];

    let mut items: Vec<ListItem> = Vec::new();
    for (i, (label, value)) in fields.into_iter().enumerate() {
        let selected = i == app.factory_model_field_index;
        let line = if selected {
            Line::from(format!("{label:>16}: {value}"))
        } else {
            let custom_style = match label {
                "API Key" if value == "********" => Some(t.success_fg_style()),
                "No Image Support" => Some(if value.trim().eq_ignore_ascii_case("yes") {
                    t.warning_fg_style()
                } else {
                    t.success_fg_style()
                }),
                _ => None,
            };
            field_line_custom(label, &value, 16, custom_style)
        };
        items.push(ListItem::new(line));
    }

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(2)].as_ref())
        .split(area);

    let list = List::new(items)
        .block(block(title))
        .highlight_style(t.selected_row_style());
    render_list(frame, list, chunks[0], Some(app.factory_model_field_index));

    let help = help_paragraph("Up/Down: select  Enter/e: edit/toggle  s: save  q/Esc: back");
    frame.render_widget(help, chunks[1]);
}

fn draw_mcp(frame: &mut Frame, app: &app::App, area: Rect) {
    let t = theme();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(2)].as_ref())
        .split(area);

    let mut items: Vec<ListItem> = Vec::new();
    for (i, s) in app.mcp_servers.iter().enumerate() {
        let selected = i == app.mcp_index;
        let status = if s.config.disabled {
            "disabled"
        } else {
            "enabled"
        };
        if selected {
            items.push(ListItem::new(Line::from(format!("{}  [{status}]", s.name))));
        } else {
            let status_style = if s.config.disabled {
                t.warning_fg_style()
            } else {
                t.success_fg_style()
            };
            items.push(ListItem::new(Line::from(vec![
                Span::raw(s.name.clone()),
                Span::raw("  "),
                Span::styled(format!("[{status}]"), status_style),
            ])));
        }
    }
    if items.is_empty() {
        items.push(ListItem::new(Line::from(Span::styled(
            "No MCP servers",
            t.placeholder_style(),
        ))));
    }

    let selected = (!app.mcp_servers.is_empty()).then_some(app.mcp_index);
    let list = List::new(items)
        .block(block(crumb_title(app, "MCP")))
        .highlight_style(t.selected_row_style());
    render_list(frame, list, chunks[0], selected);

    let help = help_paragraph(
        "Up/Down: select  Enter/e: open  n: new  b: 百智/Baizhi preset  t: toggle  d: delete  r: refresh  q/Esc: back",
    );
    frame.render_widget(help, chunks[1]);
}

fn draw_mcp_server(frame: &mut Frame, app: &app::App, area: Rect) {
    let t = theme();
    let Some(server) = app.mcp_edit_draft.as_ref() else {
        let p = Paragraph::new(vec![Line::from(Span::styled(
            "No server loaded",
            t.warning_style(),
        ))])
        .block(block("MCP Server"))
        .wrap(Wrap { trim: true });
        frame.render_widget(p, area);
        return;
    };

    let disabled = if server.config.disabled { "yes" } else { "no" };
    let server_type = match server.config.server_type {
        droidgear_core::mcp::McpServerType::Stdio => "stdio",
        droidgear_core::mcp::McpServerType::Http => "http",
    };

    let mut fields: Vec<(&str, String)> = vec![
        ("Name", not_set_if_blank(&server.name)),
        ("Type", server_type.to_string()),
        ("Disabled", disabled.to_string()),
    ];

    match server.config.server_type {
        droidgear_core::mcp::McpServerType::Stdio => {
            let args_count = server.config.args.as_ref().map(|v| v.len()).unwrap_or(0);
            let env_count = server.config.env.as_ref().map(|m| m.len()).unwrap_or(0);
            fields.push((
                "Command",
                not_set_if_blank(server.config.command.as_deref().unwrap_or("")),
            ));
            fields.push(("Args", format!("{args_count}")));
            fields.push(("Env", format!("{env_count}")));
        }
        droidgear_core::mcp::McpServerType::Http => {
            let headers_count = server.config.headers.as_ref().map(|m| m.len()).unwrap_or(0);
            fields.push((
                "URL",
                not_set_if_blank(server.config.url.as_deref().unwrap_or("")),
            ));
            fields.push(("Headers", format!("{headers_count}")));
        }
    }

    let mut items: Vec<ListItem> = Vec::new();
    for (i, (label, value)) in fields.into_iter().enumerate() {
        let selected = i == app.mcp_edit_field_index;
        let line = if selected {
            Line::from(format!("{label:>16}: {value}"))
        } else {
            let custom_style = match label {
                "Disabled" => Some(if value.trim() == "yes" {
                    t.warning_fg_style()
                } else {
                    t.success_fg_style()
                }),
                _ => None,
            };
            field_line_custom(label, &value, 16, custom_style)
        };
        items.push(ListItem::new(line));
    }

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(2)].as_ref())
        .split(area);

    let title = if server.name.trim().is_empty() {
        "MCP Server: (new)".to_string()
    } else {
        format!("MCP Server: {}", server.name)
    };
    let list = List::new(items)
        .block(block(title))
        .highlight_style(t.selected_row_style());
    render_list(frame, list, chunks[0], Some(app.mcp_edit_field_index));

    let help = help_paragraph("Up/Down: select  Enter/e: edit/open/toggle  s: save  q/Esc: back");
    frame.render_widget(help, chunks[1]);
}

fn draw_mcp_args(frame: &mut Frame, app: &app::App, area: Rect) {
    let t = theme();
    let args = app
        .mcp_edit_draft
        .as_ref()
        .and_then(|s| s.config.args.as_ref())
        .cloned()
        .unwrap_or_default();

    let mut items: Vec<ListItem> = Vec::new();
    for a in args.iter() {
        items.push(ListItem::new(Line::from(Span::raw(a.clone()))));
    }
    if items.is_empty() {
        items.push(ListItem::new(Line::from(Span::styled(
            "No args",
            t.placeholder_style(),
        ))));
    }

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(2)].as_ref())
        .split(area);

    let selected = (!args.is_empty()).then_some(app.mcp_args_index);
    let list = List::new(items)
        .block(block("MCP Args"))
        .highlight_style(t.selected_row_style());
    render_list(frame, list, chunks[0], selected);

    let help = help_paragraph("Up/Down: select  n: add  Enter/e: edit  x: delete  q/Esc: back");
    frame.render_widget(help, chunks[1]);
}

fn draw_mcp_key_values(frame: &mut Frame, app: &app::App, area: Rect) {
    let t = theme();
    let Some(server) = app.mcp_edit_draft.as_ref() else {
        let p = Paragraph::new(vec![Line::from(Span::styled(
            "No server loaded",
            t.warning_style(),
        ))])
        .block(block("MCP"))
        .wrap(Wrap { trim: true });
        frame.render_widget(p, area);
        return;
    };

    let (title, map) = match app.mcp_kv_mode {
        app::McpKeyValuesMode::Env => ("MCP Env", server.config.env.as_ref()),
        app::McpKeyValuesMode::Headers => ("MCP Headers", server.config.headers.as_ref()),
    };
    let mut entries: Vec<(String, String)> = map
        .map(|m| m.iter().map(|(k, v)| (k.clone(), v.clone())).collect())
        .unwrap_or_default();
    entries.sort_by_key(|a| a.0.to_lowercase());

    let mut items: Vec<ListItem> = Vec::new();
    for (i, (k, v)) in entries.iter().enumerate() {
        let selected = i == app.mcp_kv_index;
        if selected {
            items.push(ListItem::new(Line::from(format!("{k}={v}"))));
        } else {
            items.push(ListItem::new(Line::from(vec![
                Span::styled(k.clone(), t.dim_style()),
                Span::raw("="),
                Span::styled(v.clone(), value_style_for(v)),
            ])));
        }
    }
    if items.is_empty() {
        items.push(ListItem::new(Line::from(Span::styled(
            "No entries",
            t.placeholder_style(),
        ))));
    }

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(2)].as_ref())
        .split(area);

    let selected = (!entries.is_empty()).then_some(app.mcp_kv_index);
    let list = List::new(items)
        .block(block(title))
        .highlight_style(t.selected_row_style());
    render_list(frame, list, chunks[0], selected);

    let help = help_paragraph("Up/Down: select  n: add  Enter/e: edit  x: delete  q/Esc: back");
    frame.render_widget(help, chunks[1]);
}

fn draw_codex_profiles(frame: &mut Frame, app: &app::App, area: Rect) {
    let active = app.codex_active_id.as_deref();
    let selected_index = app.codex_index;
    draw_profile_list(
        frame,
        area,
        &crumb_title(app, "Codex Profiles"),
        app.codex_profiles
            .iter()
            .map(|p| (p.name.as_str(), p.id.as_str())),
        active,
        selected_index,
        "Up/Down: select  Enter/e: open  E: raw edit  p: preview  a: apply  n: new  c: copy  d: delete  r: refresh  q/Esc: back",
    );
}

fn draw_copilot_profiles(frame: &mut Frame, app: &app::App, area: Rect) {
    draw_profile_list(
        frame,
        area,
        &crumb_title(app, "Copilot Profiles"),
        app.copilot_profiles
            .iter()
            .map(|profile| (profile.name.as_str(), profile.id.as_str())),
        app.copilot_active_id.as_deref(),
        app.copilot_index,
        "Enter/t: run  e: edit JSON  i: import channel  n: new  c: copy  d: delete  a: apply  l: load config  r: refresh  q/Esc: back",
    );
}

fn draw_claude_settings_files(frame: &mut Frame, app: &app::App, area: Rect) {
    let selected_index = app.claude_index;
    let active_name = app
        .claude_files
        .iter()
        .find(|f| f.is_active)
        .map(|f| f.name.as_str());
    draw_profile_list(
        frame,
        area,
        "Claude Settings Files",
        app.claude_files
            .iter()
            .map(|f| (f.name.as_str(), f.path.as_str())),
        active_name,
        selected_index,
        "Up/Down: select  Enter/e: open  s: set active  t: temp run  T: temp run (skip)  p: preview  a: merge to global  l: load live  n: new  c: copy  d: delete  r: refresh  q/Esc: back",
    );
}

fn draw_claude_settings_detail(frame: &mut Frame, app: &app::App, area: Rect) {
    let t = theme();
    let Some(json) = app.claude_detail_json.as_ref() else {
        let p = Paragraph::new(vec![Line::from(Span::styled(
            "Failed to load settings",
            t.error_style(),
        ))])
        .block(block("Claude Settings"))
        .wrap(Wrap { trim: true });
        frame.render_widget(p, area);
        return;
    };

    let name = app.claude_detail_name.as_deref().unwrap_or("unknown");

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(2)].as_ref())
        .split(area);

    // Helper to read env string
    let env_str = |key: &str| -> String {
        json.get("env")
            .and_then(|e| e.get(key))
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
            .unwrap_or_else(|| "(not set)".to_string())
    };

    let base_url = env_str("ANTHROPIC_BASE_URL");
    let bearer_token = env_str("ANTHROPIC_AUTH_TOKEN");
    let token_set = !bearer_token.is_empty() && bearer_token != "(not set)";
    let model = env_str("ANTHROPIC_MODEL");
    let small_model = env_str("ANTHROPIC_DEFAULT_HAIKU_MODEL");
    let mirror = model != "(not set)"
        && small_model != "(not set)"
        && !model.is_empty()
        && model == small_model;

    let context_1m = model.ends_with("[1m]");

    let reasoning_display = json
        .as_object()
        .and_then(claude::read_claude_reasoning_effort)
        .map(|effort| claude::reasoning_effort_to_string(effort).to_string())
        .unwrap_or_else(|| "(inherit)".to_string());

    let disable_thinking = env_str("CLAUDE_CODE_DISABLE_THINKING");
    let always_thinking = json.get("alwaysThinkingEnabled").and_then(|v| v.as_bool());
    let thinking_display = match (disable_thinking.as_str(), always_thinking) {
        ("1", _) => "off".to_string(),
        (_, Some(true)) => "on".to_string(),
        _ => "inherit".to_string(),
    };

    let auto_update = json
        .get("autoUpdate")
        .and_then(|v| v.as_bool())
        .unwrap_or(true);
    let include_coauthored = json
        .get("includeCoAuthoredBy")
        .and_then(|v| v.as_bool())
        .unwrap_or(true);
    let cleanup_days = json
        .get("cleanupPeriodDays")
        .and_then(|v| v.as_u64())
        .map(|v| v.to_string())
        .unwrap_or_else(|| "30".to_string());

    let permissions_default_mode = json
        .get("permissions")
        .and_then(|p| p.get("defaultMode"))
        .and_then(|v| v.as_str())
        .unwrap_or("(unset)")
        .to_string();
    let disable_bypass = json
        .get("disableBypassPermissionsMode")
        .and_then(|v| v.as_str())
        .unwrap_or("(unset)")
        .to_string();
    let skip_dangerous = json
        .get("skipDangerousModePermissionPrompt")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let auto_compact_window = json
        .get("autoCompactWindow")
        .and_then(|v| v.as_u64())
        .map(|v| v.to_string())
        .unwrap_or_else(|| "(auto)".to_string());

    let fields: Vec<(&str, String)> = vec![
        ("Base URL", base_url),
        (
            "Bearer Token",
            if token_set {
                "********".to_string()
            } else {
                "(not set)".to_string()
            },
        ),
        ("Model", model),
        (
            "Use main for small",
            if mirror {
                "yes".to_string()
            } else {
                "no".to_string()
            },
        ),
        (
            "Small Model",
            if mirror {
                "(uses main)".to_string()
            } else if small_model == "(not set)" || small_model.is_empty() {
                "(default: claude-haiku-5-5)".to_string()
            } else {
                small_model
            },
        ),
        (
            "1M Context",
            if context_1m {
                "yes".to_string()
            } else {
                "no".to_string()
            },
        ),
        ("Reasoning", reasoning_display),
        ("Thinking", thinking_display.to_string()),
        (
            "autoUpdate",
            if auto_update {
                "yes".to_string()
            } else {
                "no".to_string()
            },
        ),
        (
            "includeCoAuthoredBy",
            if include_coauthored {
                "yes".to_string()
            } else {
                "no".to_string()
            },
        ),
        ("cleanupPeriodDays", cleanup_days),
        ("Permissions defaultMode", permissions_default_mode),
        ("disableBypass", disable_bypass),
        (
            "skipDangerousPrompt",
            if skip_dangerous {
                "yes".to_string()
            } else {
                "no".to_string()
            },
        ),
        ("Auto-compact window", auto_compact_window),
    ];

    let mut items: Vec<ListItem> = Vec::new();
    for (index, (label, value)) in fields.into_iter().enumerate() {
        let selected = index == app.claude_detail_field_index;
        let line = if selected {
            Line::from(format!("{label:>24}: {value}"))
        } else {
            let custom_style = match label {
                "Bearer Token" if value == "********" => Some(t.success_fg_style()),
                _ => None,
            };
            field_line_custom(label, &value, 24, custom_style)
        };
        items.push(ListItem::new(line));
    }

    // Mirrors the GUI warning for project-style files: the skip-dangerous
    // prompt field is not honoured outside the global file. The name is
    // "Global" only for the real global file (`validate_custom_file_name`
    // rejects "global" as a custom name, case-insensitively).
    if skip_dangerous && !name.eq_ignore_ascii_case("global") {
        items.push(ListItem::new(Line::from(Span::styled(
            "Note: skipDangerousModePermissionPrompt is only honoured in the global settings file",
            t.warning_style(),
        ))));
    }

    let dirty_marker = if app.claude_detail_dirty { " *" } else { "" };
    let list = List::new(items)
        .block(block(format!("Claude Settings: {name}{dirty_marker}")))
        .highlight_style(t.selected_row_style());
    render_list(frame, list, chunks[0], Some(app.claude_detail_field_index));

    let help = help_paragraph(
        "Up/Down: move  Enter: edit/toggle  s: save  i: import from channel  t: temp run  T: temp run (skip)  p: preview  l: load live  a: merge to global  q/Esc: back",
    );
    frame.render_widget(help, chunks[1]);
}

fn draw_opencode_profiles(frame: &mut Frame, app: &app::App, area: Rect) {
    let active = app.opencode_active_id.as_deref();
    let selected_index = app.opencode_index;
    draw_profile_list(
        frame,
        area,
        "OpenCode Profiles",
        app.opencode_profiles
            .iter()
            .map(|p| (p.name.as_str(), p.id.as_str())),
        active,
        selected_index,
        "Up/Down: select  Enter/e: open  E: raw edit  p: preview  a: apply  n: new  c: copy  d: delete  r: refresh  q/Esc: back",
    );
}

fn draw_openclaw_profiles(frame: &mut Frame, app: &app::App, area: Rect) {
    let active = app.openclaw_active_id.as_deref();
    let selected_index = app.openclaw_index;
    draw_profile_list(
        frame,
        area,
        &crumb_title(app, "OpenClaw Profiles"),
        app.openclaw_profiles
            .iter()
            .map(|p| (p.name.as_str(), p.id.as_str())),
        active,
        selected_index,
        "Up/Down: select  Enter/e: open  E: raw edit  p: preview  a: apply  n: new  c: copy  d: delete  r: refresh  q/Esc: back",
    );
}

fn draw_openclaw_profile(frame: &mut Frame, app: &app::App, area: Rect) {
    let t = theme();
    let Some(profile) = app.openclaw_detail.as_ref() else {
        let p = Paragraph::new(vec![Line::from(Span::styled(
            "Failed to load profile",
            t.error_style(),
        ))])
        .block(block("OpenClaw Profile"))
        .wrap(Wrap { trim: true });
        frame.render_widget(p, area);
        return;
    };

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints(
            [
                Constraint::Percentage(28),
                Constraint::Percentage(26),
                Constraint::Min(0),
                Constraint::Length(2),
            ]
            .as_ref(),
        )
        .split(area);

    let fields: Vec<(&str, String)> = vec![
        ("Name", profile.name.clone()),
        (
            "Description",
            profile
                .description
                .clone()
                .unwrap_or_else(|| "".to_string()),
        ),
        (
            "Default Model",
            profile
                .default_model
                .clone()
                .unwrap_or_else(|| "(none)".to_string()),
        ),
    ];

    let mut field_items: Vec<ListItem> = Vec::new();
    for (i, (label, value)) in fields.into_iter().enumerate() {
        let selected = app.openclaw_detail_focus == app::OpenClawProfileFocus::Fields
            && i == app.openclaw_detail_field_index;
        let line = if selected {
            Line::from(format!("{label:>14}: {value}"))
        } else {
            field_line(label, &value, 14)
        };
        field_items.push(ListItem::new(line));
    }
    let field_selected = (app.openclaw_detail_focus == app::OpenClawProfileFocus::Fields)
        .then_some(app.openclaw_detail_field_index);
    let field_list = List::new(field_items)
        .block(block_focus(
            format!("OpenClaw Profile: {}", profile.name),
            app.openclaw_detail_focus == app::OpenClawProfileFocus::Fields,
        ))
        .highlight_style(t.selected_row_style());
    render_list(frame, field_list, chunks[0], field_selected);

    let failovers = profile.failover_models.as_deref().unwrap_or(&[]);
    let mut failover_items: Vec<ListItem> = Vec::new();
    for r in failovers.iter() {
        failover_items.push(ListItem::new(Line::from(Span::raw(r.clone()))));
    }
    if failover_items.is_empty() {
        failover_items.push(ListItem::new(Line::from(Span::styled(
            "No failover models",
            t.placeholder_style(),
        ))));
    }
    let failover_list = List::new(failover_items).block(block_focus(
        "Failover Models (Tab to focus)",
        app.openclaw_detail_focus == app::OpenClawProfileFocus::Failover,
    ));
    let failover_selected = (app.openclaw_detail_focus == app::OpenClawProfileFocus::Failover
        && !failovers.is_empty())
    .then_some(app.openclaw_detail_failover_index);
    let failover_list = failover_list.highlight_style(t.selected_row_style());
    render_list(frame, failover_list, chunks[1], failover_selected);

    let mut provider_items: Vec<ListItem> = Vec::new();
    for pid in app.openclaw_detail_provider_ids.iter() {
        provider_items.push(ListItem::new(Line::from(Span::raw(pid.clone()))));
    }
    if provider_items.is_empty() {
        provider_items.push(ListItem::new(Line::from(Span::styled(
            "No providers",
            t.placeholder_style(),
        ))));
    }
    let provider_list = List::new(provider_items).block(block_focus(
        "Providers (Tab to focus)",
        app.openclaw_detail_focus == app::OpenClawProfileFocus::Providers,
    ));
    let provider_selected = (app.openclaw_detail_focus == app::OpenClawProfileFocus::Providers
        && !app.openclaw_detail_provider_ids.is_empty())
    .then_some(app.openclaw_detail_provider_index);
    let provider_list = provider_list.highlight_style(t.selected_row_style());
    render_list(frame, provider_list, chunks[2], provider_selected);

    let help = help_paragraph(
        "Tab: switch  Up/Down: move  Enter/e: edit/open  n: add  d: delete  l: load live  h: helpers  p: preview  a: apply  q/Esc: back",
    );
    frame.render_widget(help, chunks[3]);
}

fn draw_openclaw_provider(frame: &mut Frame, app: &app::App, area: Rect) {
    let t = theme();
    let Some(profile) = app.openclaw_detail.as_ref() else {
        let p = Paragraph::new(vec![Line::from(Span::styled(
            "Failed to load profile",
            t.error_style(),
        ))])
        .block(block("OpenClaw Provider"))
        .wrap(Wrap { trim: true });
        frame.render_widget(p, area);
        return;
    };
    let Some(provider_id) = app.openclaw_provider_id.as_deref() else {
        let p = Paragraph::new(vec![Line::from(Span::styled(
            "No provider selected",
            t.warning_style(),
        ))])
        .block(block("OpenClaw Provider"))
        .wrap(Wrap { trim: true });
        frame.render_widget(p, area);
        return;
    };
    let Some(config) = profile.providers.get(provider_id) else {
        let p = Paragraph::new(vec![Line::from(Span::styled(
            "Provider not found",
            t.error_style(),
        ))])
        .block(block("OpenClaw Provider"))
        .wrap(Wrap { trim: true });
        frame.render_widget(p, area);
        return;
    };

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints(
            [
                Constraint::Percentage(45),
                Constraint::Min(0),
                Constraint::Length(2),
            ]
            .as_ref(),
        )
        .split(area);

    let api_key_set = config
        .api_key
        .as_deref()
        .is_some_and(|k| !k.trim().is_empty());
    let api_type = config.api.as_deref().unwrap_or("openai-completions");

    let provider_fields: Vec<(&str, String)> = vec![
        (
            "Base URL",
            config.base_url.clone().unwrap_or_else(|| "".to_string()),
        ),
        (
            "API Key",
            if api_key_set {
                "********".to_string()
            } else {
                "(not set)".to_string()
            },
        ),
        ("API Type", api_type.to_string()),
    ];

    let mut field_items: Vec<ListItem> = Vec::new();
    for (i, (label, value)) in provider_fields.into_iter().enumerate() {
        let selected = app.openclaw_provider_focus == app::CodexDetailFocus::Fields
            && i == app.openclaw_provider_field_index;
        let line = if selected {
            Line::from(format!("{label:>14}: {value}"))
        } else {
            let custom_style = match label {
                "API Key" if value == "********" => Some(t.success_fg_style()),
                _ => None,
            };
            field_line_custom(label, &value, 14, custom_style)
        };
        field_items.push(ListItem::new(line));
    }
    let fields_list = List::new(field_items).block(block_focus(
        format!("OpenClaw Provider: {provider_id}"),
        app.openclaw_provider_focus == app::CodexDetailFocus::Fields,
    ));
    let fields_selected = (app.openclaw_provider_focus == app::CodexDetailFocus::Fields)
        .then_some(app.openclaw_provider_field_index);
    let fields_list = fields_list.highlight_style(t.selected_row_style());
    render_list(frame, fields_list, chunks[0], fields_selected);

    let mut model_items: Vec<ListItem> = Vec::new();
    for m in config.models.iter() {
        model_items.push(ListItem::new(Line::from(Span::raw(m.id.clone()))));
    }
    if model_items.is_empty() {
        model_items.push(ListItem::new(Line::from(Span::styled(
            "No models",
            t.placeholder_style(),
        ))));
    }
    let models_list = List::new(model_items).block(block_focus(
        "Models (Tab to focus)",
        app.openclaw_provider_focus == app::CodexDetailFocus::Providers,
    ));
    let models_selected = (app.openclaw_provider_focus == app::CodexDetailFocus::Providers
        && !config.models.is_empty())
    .then_some(app.openclaw_provider_model_index);
    let models_list = models_list.highlight_style(t.selected_row_style());
    render_list(frame, models_list, chunks[1], models_selected);

    let help = help_paragraph(
        "Tab: switch  Up/Down: move  Enter/e: edit/open  n: add model  d: delete model  q/Esc: back",
    );
    frame.render_widget(help, chunks[2]);
}

fn draw_openclaw_model(frame: &mut Frame, app: &app::App, area: Rect) {
    let t = theme();
    let Some(profile) = app.openclaw_detail.as_ref() else {
        let p = Paragraph::new(vec![Line::from(Span::styled(
            "Failed to load profile",
            t.error_style(),
        ))])
        .block(block("OpenClaw Model"))
        .wrap(Wrap { trim: true });
        frame.render_widget(p, area);
        return;
    };
    let Some(provider_id) = app.openclaw_provider_id.as_deref() else {
        let p = Paragraph::new(vec![Line::from(Span::styled(
            "No provider selected",
            t.warning_style(),
        ))])
        .block(block("OpenClaw Model"))
        .wrap(Wrap { trim: true });
        frame.render_widget(p, area);
        return;
    };
    let Some(provider) = profile.providers.get(provider_id) else {
        let p = Paragraph::new(vec![Line::from(Span::styled(
            "Provider not found",
            t.error_style(),
        ))])
        .block(block("OpenClaw Model"))
        .wrap(Wrap { trim: true });
        frame.render_widget(p, area);
        return;
    };
    let Some(model) = provider.models.get(app.openclaw_provider_model_index) else {
        let p = Paragraph::new(vec![Line::from(Span::styled(
            "Model not found",
            t.error_style(),
        ))])
        .block(block("OpenClaw Model"))
        .wrap(Wrap { trim: true });
        frame.render_widget(p, area);
        return;
    };

    let input_text = model.input.iter().any(|t| t == "text");
    let input_image = model.input.iter().any(|t| t == "image");

    let fields: Vec<(&str, String)> = vec![
        ("Model ID", model.id.clone()),
        ("Name", model.name.clone().unwrap_or_else(|| "".to_string())),
        (
            "Context Window",
            model
                .context_window
                .map(|v| v.to_string())
                .unwrap_or_default(),
        ),
        (
            "Max Output Tokens",
            model.max_tokens.map(|v| v.to_string()).unwrap_or_default(),
        ),
        (
            "Reasoning",
            if model.reasoning { "on" } else { "off" }.to_string(),
        ),
        (
            "Input Text",
            if input_text { "on" } else { "off" }.to_string(),
        ),
        (
            "Input Image",
            if input_image { "on" } else { "off" }.to_string(),
        ),
    ];

    let mut items: Vec<ListItem> = Vec::new();
    for (i, (label, value)) in fields.into_iter().enumerate() {
        let selected = i == app.openclaw_model_field_index;
        let line = if selected {
            Line::from(format!("{label:>14}: {value}"))
        } else {
            field_line(label, &value, 14)
        };
        items.push(ListItem::new(line));
    }

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(2)].as_ref())
        .split(area);

    let list = List::new(items)
        .block(block("OpenClaw Model"))
        .highlight_style(t.selected_row_style());
    render_list(frame, list, chunks[0], Some(app.openclaw_model_field_index));

    let help = help_paragraph("Up/Down: select  Enter/e: edit/toggle  q/Esc: back");
    frame.render_widget(help, chunks[1]);
}

fn draw_openclaw_helpers(frame: &mut Frame, app: &app::App, area: Rect) {
    let t = theme();
    let Some(profile) = app.openclaw_detail.as_ref() else {
        let p = Paragraph::new(vec![Line::from(Span::styled(
            "Failed to load profile",
            t.error_style(),
        ))])
        .block(block(crumb_title(app, "OpenClaw Helpers")))
        .wrap(Wrap { trim: true });
        frame.render_widget(p, area);
        return;
    };

    let cfg = profile.block_streaming_config.as_ref();
    let default_mode = cfg
        .and_then(|c| c.block_streaming_default.as_deref())
        .unwrap_or("on");
    let break_mode = cfg
        .and_then(|c| c.block_streaming_break.as_deref())
        .unwrap_or("text_end");
    let min_chars = cfg
        .and_then(|c| c.block_streaming_chunk.as_ref())
        .and_then(|c| c.min_chars)
        .unwrap_or(200);
    let max_chars = cfg
        .and_then(|c| c.block_streaming_chunk.as_ref())
        .and_then(|c| c.max_chars)
        .unwrap_or(600);
    let idle_ms = cfg
        .and_then(|c| c.block_streaming_coalesce.as_ref())
        .and_then(|c| c.idle_ms)
        .unwrap_or(200);
    let telegram_block = cfg
        .and_then(|c| c.telegram_channel.as_ref())
        .and_then(|t| t.block_streaming)
        .unwrap_or(true);
    let telegram_chunk = cfg
        .and_then(|c| c.telegram_channel.as_ref())
        .and_then(|t| t.chunk_mode.as_deref())
        .unwrap_or("newline");

    let fields: Vec<(&str, String)> = vec![
        ("Default", default_mode.to_string()),
        ("Break", break_mode.to_string()),
        ("Min Chars", min_chars.to_string()),
        ("Max Chars", max_chars.to_string()),
        ("Idle Ms", idle_ms.to_string()),
        (
            "Telegram Block",
            if telegram_block { "on" } else { "off" }.to_string(),
        ),
        ("Telegram Mode", telegram_chunk.to_string()),
    ];

    let mut items: Vec<ListItem> = Vec::new();
    for (i, (label, value)) in fields.into_iter().enumerate() {
        let selected = i == app.openclaw_helpers_field_index;
        let line = if selected {
            Line::from(format!("{label:>14}: {value}"))
        } else {
            field_line(label, &value, 14)
        };
        items.push(ListItem::new(line));
    }

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(2)].as_ref())
        .split(area);

    let list = List::new(items)
        .block(block(crumb_title(app, "OpenClaw Helpers")))
        .highlight_style(t.selected_row_style());
    render_list(
        frame,
        list,
        chunks[0],
        Some(app.openclaw_helpers_field_index),
    );

    let help =
        help_paragraph("Up/Down: select  Enter/e: edit/toggle  x: reset defaults  q/Esc: back");
    frame.render_widget(help, chunks[1]);
}

fn draw_openclaw_subagents(frame: &mut Frame, app: &app::App, area: Rect) {
    let t = theme();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(2)].as_ref())
        .split(area);

    // Derive allowed set from main agent
    let allowed: std::collections::HashSet<String> = app
        .openclaw_subagents
        .iter()
        .find(|a| a.id == "main")
        .and_then(|main| main.subagents.as_ref())
        .and_then(|sa| sa.allow_agents.as_ref())
        .map(|list| list.iter().cloned().collect())
        .unwrap_or_default();

    let non_main: Vec<_> = app
        .openclaw_subagents
        .iter()
        .filter(|a| a.id != "main")
        .collect();

    let mut items: Vec<ListItem> = Vec::new();
    for (i, agent) in non_main.iter().enumerate() {
        let selected = i == app.openclaw_subagents_index;
        let emoji = agent
            .identity
            .as_ref()
            .and_then(|id| id.emoji.as_deref())
            .unwrap_or("");
        let name = agent.name.as_deref().unwrap_or(&agent.id);
        let model = agent
            .model
            .as_ref()
            .and_then(|m| m.primary.as_deref())
            .unwrap_or("(no model)");
        let is_allowed = allowed.contains(&agent.id);
        let status = if is_allowed { "allowed" } else { "disallowed" };

        if selected {
            items.push(ListItem::new(Line::from(format!(
                "{emoji} {name}  ({model})  [{status}]"
            ))));
        } else {
            let status_style = if is_allowed {
                t.success_fg_style()
            } else {
                t.warning_fg_style()
            };
            items.push(ListItem::new(Line::from(vec![
                Span::raw(format!("{emoji} {name}")),
                Span::styled(format!("  ({model})"), t.dim_style()),
                Span::raw("  "),
                Span::styled(format!("[{status}]"), status_style),
            ])));
        }
    }

    if items.is_empty() {
        items.push(ListItem::new(Line::from(Span::styled(
            "No subagents",
            t.placeholder_style(),
        ))));
    }

    let selected = (!non_main.is_empty()).then_some(app.openclaw_subagents_index);
    let list = List::new(items)
        .block(block(crumb_title(app, "OpenClaw Subagents")))
        .highlight_style(t.selected_row_style());
    render_list(frame, list, chunks[0], selected);

    let help = help_paragraph(
        "Up/Down: select  Enter/e: edit  n: new  d: delete  t: toggle allow  r: refresh  q/Esc: back",
    );
    frame.render_widget(help, chunks[1]);
}

fn draw_openclaw_subagent_detail(frame: &mut Frame, app: &app::App, area: Rect) {
    let t = theme();
    let Some(agent) = app.openclaw_subagent_detail.as_ref() else {
        let p = Paragraph::new(vec![Line::from(Span::styled(
            "No subagent loaded",
            t.warning_style(),
        ))])
        .block(block("Subagent"))
        .wrap(Wrap { trim: true });
        frame.render_widget(p, area);
        return;
    };

    let name = agent.name.as_deref().unwrap_or("(none)").to_string();
    let emoji = agent
        .identity
        .as_ref()
        .and_then(|id| id.emoji.as_deref())
        .unwrap_or("(none)")
        .to_string();
    let primary_model = agent
        .model
        .as_ref()
        .and_then(|m| m.primary.as_deref())
        .unwrap_or("(none)")
        .to_string();
    let tools_profile = agent
        .tools
        .as_ref()
        .and_then(|t| t.profile.as_deref())
        .unwrap_or("(none)")
        .to_string();
    let workspace = agent.workspace.as_deref().unwrap_or("(none)").to_string();

    let fields: Vec<(&str, String)> = vec![
        ("Name", name),
        ("Emoji", emoji),
        ("Primary Model", primary_model),
        ("Tools Profile", tools_profile),
        ("Workspace", workspace),
    ];

    let mut items: Vec<ListItem> = Vec::new();
    for (i, (label, value)) in fields.into_iter().enumerate() {
        let selected = i == app.openclaw_subagent_field_index;
        let line = if selected {
            Line::from(format!("{label:>14}: {value}"))
        } else {
            field_line(label, &value, 14)
        };
        items.push(ListItem::new(line));
    }

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(2)].as_ref())
        .split(area);

    let title = format!("Subagent: {}", agent.id);
    let list = List::new(items)
        .block(block(title))
        .highlight_style(t.selected_row_style());
    render_list(
        frame,
        list,
        chunks[0],
        Some(app.openclaw_subagent_field_index),
    );

    let help = help_paragraph("Up/Down: select  Enter/e: edit  q/Esc: back");
    frame.render_widget(help, chunks[1]);
}

fn draw_opencode_profile(frame: &mut Frame, app: &app::App, area: Rect) {
    let t = theme();
    let Some(profile) = app.opencode_detail.as_ref() else {
        let p = Paragraph::new(vec![Line::from(Span::styled(
            "Failed to load profile",
            t.error_style(),
        ))])
        .block(block("OpenCode Profile"))
        .wrap(Wrap { trim: true });
        frame.render_widget(p, area);
        return;
    };

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints(
            [
                Constraint::Percentage(45),
                Constraint::Min(0),
                Constraint::Length(2),
            ]
            .as_ref(),
        )
        .split(area);

    let fields: Vec<(&str, String)> = vec![
        ("Name", profile.name.clone()),
        (
            "Description",
            profile
                .description
                .clone()
                .unwrap_or_else(|| "".to_string()),
        ),
    ];

    let mut lines: Vec<Line> = Vec::new();
    for (i, (label, value)) in fields.into_iter().enumerate() {
        let selected = app.opencode_detail_focus == app::CodexDetailFocus::Fields
            && i == app.opencode_detail_field_index;
        let label_style = if selected {
            t.selected_style()
        } else {
            t.dim_style()
        };
        let value_style = if selected {
            t.selected_style()
        } else {
            value_style_for(&value)
        };
        lines.push(Line::from(vec![
            Span::styled(format!("{label:>16}: "), label_style),
            Span::styled(value, value_style),
        ]));
    }

    let fields_block = Paragraph::new(lines)
        .block(block_focus(
            format!("OpenCode Profile: {}", profile.name),
            app.opencode_detail_focus == app::CodexDetailFocus::Fields,
        ))
        .wrap(Wrap { trim: false });
    frame.render_widget(fields_block, chunks[0]);

    let mut provider_items: Vec<ListItem> = Vec::new();
    for pid in app.opencode_detail_provider_ids.iter() {
        provider_items.push(ListItem::new(Line::from(Span::raw(pid.clone()))));
    }
    if provider_items.is_empty() {
        provider_items.push(ListItem::new(Line::from(Span::styled(
            "No providers",
            t.placeholder_style(),
        ))));
    }

    let providers_selected = (app.opencode_detail_focus == app::CodexDetailFocus::Providers
        && !app.opencode_detail_provider_ids.is_empty())
    .then_some(app.opencode_detail_provider_index);
    let providers_list = List::new(provider_items)
        .block(block_focus(
            "Providers (Tab to focus)",
            app.opencode_detail_focus == app::CodexDetailFocus::Providers,
        ))
        .highlight_style(t.selected_row_style());
    render_list(frame, providers_list, chunks[1], providers_selected);

    let help = help_paragraph(
        "Tab: switch  Up/Down: move  Enter/e: edit/open  n: add provider  d: delete provider  i: import live  p: preview  a: apply  q/Esc: back",
    );
    frame.render_widget(help, chunks[2]);
}

fn draw_opencode_provider(frame: &mut Frame, app: &app::App, area: Rect) {
    let t = theme();
    let Some(profile) = app.opencode_detail.as_ref() else {
        let p = Paragraph::new(vec![Line::from(Span::styled(
            "Failed to load profile",
            t.error_style(),
        ))])
        .block(block("OpenCode Provider"))
        .wrap(Wrap { trim: true });
        frame.render_widget(p, area);
        return;
    };
    let Some(provider_id) = app.opencode_provider_id.as_deref() else {
        let p = Paragraph::new(vec![Line::from(Span::styled(
            "No provider selected",
            t.warning_style(),
        ))])
        .block(block("OpenCode Provider"))
        .wrap(Wrap { trim: true });
        frame.render_widget(p, area);
        return;
    };
    let Some(config) = profile.providers.get(provider_id) else {
        let p = Paragraph::new(vec![Line::from(Span::styled(
            "Provider not found",
            t.error_style(),
        ))])
        .block(block("OpenCode Provider"))
        .wrap(Wrap { trim: true });
        frame.render_widget(p, area);
        return;
    };

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints(
            [
                Constraint::Percentage(45),
                Constraint::Min(0),
                Constraint::Length(2),
            ]
            .as_ref(),
        )
        .split(area);

    let base_url = config
        .options
        .as_ref()
        .and_then(|o| o.base_url.as_deref())
        .unwrap_or("");
    let timeout = config
        .options
        .as_ref()
        .and_then(|o| o.timeout)
        .map(|t| t.to_string())
        .unwrap_or_else(|| "".to_string());
    let api_key_set = profile
        .auth
        .get(provider_id)
        .and_then(|v| v.get("key"))
        .and_then(|k| k.as_str())
        .is_some_and(|k| !k.trim().is_empty());

    let provider_fields: Vec<(&str, String)> = vec![
        (
            "Display Name",
            config.name.clone().unwrap_or_else(|| "".to_string()),
        ),
        ("NPM", not_set_if_blank(config.npm.as_deref().unwrap_or(""))),
        ("Base URL", base_url.to_string()),
        (
            "API Key",
            if api_key_set {
                "********".to_string()
            } else {
                "(not set)".to_string()
            },
        ),
        ("Timeout", timeout),
    ];

    let mut field_items: Vec<ListItem> = Vec::new();
    for (i, (label, value)) in provider_fields.into_iter().enumerate() {
        let selected = app.opencode_provider_focus == app::CodexDetailFocus::Fields
            && i == app.opencode_provider_field_index;
        let line = if selected {
            Line::from(format!("{label:>16}: {value}"))
        } else {
            let custom_style = match label {
                "API Key" if value == "********" => Some(t.success_fg_style()),
                _ => None,
            };
            field_line_custom(label, &value, 16, custom_style)
        };
        field_items.push(ListItem::new(line));
    }
    let fields_list = List::new(field_items).block(block_focus(
        format!("OpenCode Provider: {provider_id}"),
        app.opencode_provider_focus == app::CodexDetailFocus::Fields,
    ));
    let fields_selected = (app.opencode_provider_focus == app::CodexDetailFocus::Fields)
        .then_some(app.opencode_provider_field_index);
    let fields_list = fields_list.highlight_style(t.selected_row_style());
    render_list(frame, fields_list, chunks[0], fields_selected);

    let mut model_items: Vec<ListItem> = Vec::new();
    for mid in app.opencode_provider_model_ids.iter() {
        model_items.push(ListItem::new(Line::from(Span::raw(mid.clone()))));
    }
    if model_items.is_empty() {
        model_items.push(ListItem::new(Line::from(Span::styled(
            "No models",
            t.placeholder_style(),
        ))));
    }
    let models_list = List::new(model_items).block(block_focus(
        "Models (Tab to focus)",
        app.opencode_provider_focus == app::CodexDetailFocus::Providers,
    ));
    let models_selected = (app.opencode_provider_focus == app::CodexDetailFocus::Providers
        && !app.opencode_provider_model_ids.is_empty())
    .then_some(app.opencode_provider_model_index);
    let models_list = models_list.highlight_style(t.selected_row_style());
    render_list(frame, models_list, chunks[1], models_selected);

    let help = help_paragraph(
        "Tab: switch  Up/Down: move  Enter/e: edit/open  n: add model  d: delete model  q/Esc: back",
    );
    frame.render_widget(help, chunks[2]);
}

fn draw_opencode_model(frame: &mut Frame, app: &app::App, area: Rect) {
    let t = theme();
    let Some(profile) = app.opencode_detail.as_ref() else {
        let p = Paragraph::new(vec![Line::from(Span::styled(
            "Failed to load profile",
            t.error_style(),
        ))])
        .block(block("OpenCode Model"))
        .wrap(Wrap { trim: true });
        frame.render_widget(p, area);
        return;
    };
    let Some(provider_id) = app.opencode_provider_id.as_deref() else {
        let p = Paragraph::new(vec![Line::from(Span::styled(
            "No provider selected",
            t.warning_style(),
        ))])
        .block(block("OpenCode Model"))
        .wrap(Wrap { trim: true });
        frame.render_widget(p, area);
        return;
    };
    let Some(model_id) = app.opencode_model_id.as_deref() else {
        let p = Paragraph::new(vec![Line::from(Span::styled(
            "No model selected",
            t.warning_style(),
        ))])
        .block(block("OpenCode Model"))
        .wrap(Wrap { trim: true });
        frame.render_widget(p, area);
        return;
    };
    let model = profile
        .providers
        .get(provider_id)
        .and_then(|p| p.models.as_ref())
        .and_then(|m| m.get(model_id));
    let Some(model) = model else {
        let p = Paragraph::new(vec![Line::from(Span::styled(
            "Model not found",
            t.error_style(),
        ))])
        .block(block("OpenCode Model"))
        .wrap(Wrap { trim: true });
        frame.render_widget(p, area);
        return;
    };

    let context = model
        .limit
        .as_ref()
        .and_then(|l| l.context)
        .map(|v| v.to_string())
        .unwrap_or_else(|| "".to_string());
    let output = model
        .limit
        .as_ref()
        .and_then(|l| l.output)
        .map(|v| v.to_string())
        .unwrap_or_else(|| "".to_string());

    let fields: Vec<(&str, String)> = vec![
        (
            "Display Name",
            model.name.clone().unwrap_or_else(|| "".to_string()),
        ),
        ("Context Limit", context),
        ("Output Limit", output),
    ];

    let mut items: Vec<ListItem> = Vec::new();
    for (i, (label, value)) in fields.into_iter().enumerate() {
        let selected = i == app.opencode_model_field_index;
        let line = if selected {
            Line::from(format!("{label:>16}: {value}"))
        } else {
            field_line(label, &value, 16)
        };
        items.push(ListItem::new(line));
    }

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(2)].as_ref())
        .split(area);

    let list = List::new(items)
        .block(block(format!("OpenCode Model: {model_id}")))
        .highlight_style(t.selected_row_style());
    render_list(frame, list, chunks[0], Some(app.opencode_model_field_index));

    let help = help_paragraph("Up/Down: select  Enter/e: edit  q/Esc: back");
    frame.render_widget(help, chunks[1]);
}

fn draw_codex_profile(frame: &mut Frame, app: &app::App, area: Rect) {
    let t = theme();
    let Some(profile) = app.codex_detail.as_ref() else {
        let p = Paragraph::new(vec![Line::from(Span::styled(
            "Failed to load profile",
            t.error_style(),
        ))])
        .block(block("Codex Profile"))
        .wrap(Wrap { trim: true });
        frame.render_widget(p, area);
        return;
    };

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints(
            [
                Constraint::Percentage(45),
                Constraint::Min(0),
                Constraint::Length(2),
            ]
            .as_ref(),
        )
        .split(area);

    let mut lines: Vec<Line> = Vec::new();
    let effort = profile
        .model_reasoning_effort
        .as_deref()
        .unwrap_or("(none)");
    let api_key_set = profile
        .api_key
        .as_deref()
        .is_some_and(|k| !k.trim().is_empty());

    let model_provider_display = if profile.model_provider == "openai" {
        "openai".to_string()
    } else {
        "custom".to_string()
    };
    let auth_profile_display = if profile.model_provider != "openai" {
        "(n/a)".to_string()
    } else {
        profile
            .auth_profile_name
            .clone()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "(none)".to_string())
    };
    let fields: Vec<(&str, String)> = vec![
        ("Name", profile.name.clone()),
        (
            "Description",
            profile
                .description
                .clone()
                .unwrap_or_else(|| "".to_string()),
        ),
        ("Model Provider", model_provider_display),
        ("Auth Profile", auth_profile_display),
        ("Model", profile.model.clone()),
        ("Reasoning Effort", effort.to_string()),
        (
            "API Key",
            if api_key_set {
                "********".to_string()
            } else {
                "(not set)".to_string()
            },
        ),
        (
            "Discover models with API key",
            if profile.api_key_model_discovery {
                "[x]".to_string()
            } else {
                "[ ]".to_string()
            },
        ),
    ];

    for (i, (label, value)) in fields.into_iter().enumerate() {
        let selected = app.codex_detail_focus == app::CodexDetailFocus::Fields
            && i == app.codex_detail_field_index;
        let label_style = if selected {
            t.selected_style()
        } else {
            t.dim_style()
        };
        let value_style = if selected {
            t.selected_style()
        } else if label == "API Key" && value == "********" {
            t.success_fg_style()
        } else {
            value_style_for(&value)
        };
        lines.push(Line::from(vec![
            Span::styled(format!("{label:>16}: "), label_style),
            Span::styled(value, value_style),
        ]));
    }

    let fields_block = Paragraph::new(lines)
        .block(block_focus(
            format!("Codex Profile: {}", profile.name),
            app.codex_detail_focus == app::CodexDetailFocus::Fields,
        ))
        .wrap(Wrap { trim: false });
    frame.render_widget(fields_block, chunks[0]);

    let openai_mode = profile.model_provider == "openai";
    let mut provider_items: Vec<ListItem> = Vec::new();
    if openai_mode {
        provider_items.push(ListItem::new(Line::from(Span::styled(
            "Hidden (model provider = openai)",
            t.placeholder_style(),
        ))));
        provider_items.push(ListItem::new(Line::from(Span::styled(
            "If account/read failed: codex logout",
            t.placeholder_style(),
        ))));
    } else {
        for pid in app.codex_detail_provider_ids.iter() {
            let active_tag = if pid == &profile.model_provider {
                " *"
            } else {
                ""
            };
            if active_tag.is_empty() {
                provider_items.push(ListItem::new(Line::from(Span::raw(pid.clone()))));
            } else {
                provider_items.push(ListItem::new(Line::from(vec![
                    Span::raw(pid.clone()),
                    Span::styled(active_tag.to_string(), t.success_style()),
                ])));
            }
        }
        if provider_items.is_empty() {
            provider_items.push(ListItem::new(Line::from(Span::styled(
                "No providers",
                t.placeholder_style(),
            ))));
        }
    }
    let providers_selected = (app.codex_detail_focus == app::CodexDetailFocus::Providers
        && !openai_mode
        && !app.codex_detail_provider_ids.is_empty())
    .then_some(app.codex_detail_provider_index);
    let providers_title = if openai_mode {
        "Providers (disabled for openai)"
    } else {
        "Providers (Tab to focus)"
    };
    let providers_list = List::new(provider_items)
        .block(block_focus(
            providers_title,
            app.codex_detail_focus == app::CodexDetailFocus::Providers,
        ))
        .highlight_style(t.selected_row_style());
    render_list(frame, providers_list, chunks[1], providers_selected);

    let help = help_paragraph(
        "Tab: switch  Up/Down: move  Enter/e: edit/open  n: add provider  s: set active  d: delete provider  l: load live  p: preview  a: apply  q/Esc: back",
    );
    frame.render_widget(help, chunks[2]);
}

fn draw_codex_provider(frame: &mut Frame, app: &app::App, area: Rect) {
    let t = theme();
    let Some(profile) = app.codex_detail.as_ref() else {
        let p = Paragraph::new(vec![Line::from(Span::styled(
            "Failed to load profile",
            t.error_style(),
        ))])
        .block(block("Codex Provider"))
        .wrap(Wrap { trim: true });
        frame.render_widget(p, area);
        return;
    };
    let Some(provider_id) = app.codex_provider_id.as_deref() else {
        let p = Paragraph::new(vec![Line::from(Span::styled(
            "No provider selected",
            t.warning_style(),
        ))])
        .block(block("Codex Provider"))
        .wrap(Wrap { trim: true });
        frame.render_widget(p, area);
        return;
    };
    let Some(config) = profile.providers.get(provider_id) else {
        let p = Paragraph::new(vec![Line::from(Span::styled(
            "Provider not found",
            t.error_style(),
        ))])
        .block(block("Codex Provider"))
        .wrap(Wrap { trim: true });
        frame.render_widget(p, area);
        return;
    };

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(2)].as_ref())
        .split(area);

    let wire_api = config.wire_api.as_deref().unwrap_or("responses");
    let effort = config.model_reasoning_effort.as_deref().unwrap_or("(none)");
    let api_key_set = config
        .api_key
        .as_deref()
        .is_some_and(|k| !k.trim().is_empty());

    let fields: Vec<(&str, String)> = vec![
        (
            "Name",
            config.name.clone().unwrap_or_else(|| "".to_string()),
        ),
        (
            "Base URL",
            config.base_url.clone().unwrap_or_else(|| "".to_string()),
        ),
        ("Wire API", wire_api.to_string()),
        (
            "Model",
            not_set_if_blank(config.model.as_deref().unwrap_or("")),
        ),
        (
            "Context Window",
            config
                .model_context_window
                .map(|v| v.to_string())
                .unwrap_or_else(|| "(not set)".to_string()),
        ),
        (
            "Auto Compact",
            config
                .model_auto_compact_token_limit
                .map(|v| v.to_string())
                .unwrap_or_else(|| "(not set)".to_string()),
        ),
        ("Reasoning Effort", effort.to_string()),
        (
            "API Key",
            if api_key_set {
                "********".to_string()
            } else {
                "(not set)".to_string()
            },
        ),
    ];

    let mut items: Vec<ListItem> = Vec::new();
    for (i, (label, value)) in fields.into_iter().enumerate() {
        let selected = i == app.codex_provider_field_index;
        let line = if selected {
            Line::from(format!("{label:>16}: {value}"))
        } else {
            let custom_style = match label {
                "API Key" if value == "********" => Some(t.success_fg_style()),
                _ => None,
            };
            field_line_custom(label, &value, 16, custom_style)
        };
        items.push(ListItem::new(line));
    }

    let list = List::new(items)
        .block(block(format!("Codex Provider: {provider_id}")))
        .highlight_style(t.selected_row_style());
    render_list(frame, list, chunks[0], Some(app.codex_provider_field_index));

    let help = help_paragraph("Up/Down: select  Enter/e: edit  q/Esc: back");
    frame.render_widget(help, chunks[1]);
}

fn format_compact_tokens(tokens: f64) -> String {
    let value = if tokens.is_finite() && tokens > 0.0 {
        tokens
    } else {
        0.0
    };
    if value >= 1_000_000.0 {
        format!("{:.1}M", value / 1_000_000.0)
    } else if value >= 1_000.0 {
        format!("{:.1}K", value / 1_000.0)
    } else {
        format!("{:.0}", value)
    }
}

fn append_session_token_spans(
    spans: &mut Vec<Span<'static>>,
    usage: &droidgear_core::sessions::TokenUsage,
    selected: bool,
    t: &Theme,
) {
    let total_tokens = format_compact_tokens(usage.total_tokens());
    spans.push(Span::raw("  "));
    if selected {
        spans.push(Span::raw(format!("{total_tokens} tok")));
    } else {
        spans.push(Span::styled(format!("{total_tokens} tok"), t.dim_style()));
    }
    if let Some(rate) = usage.cache_hit_rate() {
        spans.push(Span::raw("  "));
        let cache_text = format!("cache {rate:.1}%");
        if selected {
            spans.push(Span::raw(cache_text));
        } else {
            let style = if rate >= 70.0 {
                t.success_fg_style()
            } else if rate >= 30.0 {
                t.warning_fg_style()
            } else {
                t.dim_style()
            };
            spans.push(Span::styled(cache_text, style));
        }
    }
}

fn draw_sessions(frame: &mut Frame, app: &app::App, area: Rect) {
    let t = theme();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(2)].as_ref())
        .split(area);

    let mut items: Vec<ListItem> = Vec::new();
    for (i, s) in app.sessions.iter().enumerate() {
        let selected = i == app.sessions_index;
        let mut spans = vec![
            Span::raw(s.title.clone()),
            Span::raw("  "),
            if selected {
                Span::raw(format!("[{}]", s.project))
            } else {
                Span::styled(format!("[{}]", s.project), t.dim_style())
            },
            Span::raw("  "),
            Span::styled(s.model.clone(), t.key_style()),
        ];
        append_session_token_spans(&mut spans, &s.token_usage, selected, t);
        items.push(ListItem::new(Line::from(spans)));
    }
    if items.is_empty() {
        items.push(ListItem::new(Line::from(Span::styled(
            "No sessions",
            t.placeholder_style(),
        ))));
    }

    let selected = (!app.sessions.is_empty()).then_some(app.sessions_index);
    let list = List::new(items)
        .block(block(crumb_title(app, "Sessions")))
        .highlight_style(t.selected_row_style());
    render_list(frame, list, chunks[0], selected);

    let help = help_paragraph(
        "Up/Down: select  Enter/v: view  e: export  E: batch export  d: delete  r: refresh  q/Esc: back",
    );
    frame.render_widget(help, chunks[1]);
}

fn draw_codex_sessions(frame: &mut Frame, app: &app::App, area: Rect) {
    let t = theme();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(2)].as_ref())
        .split(area);

    let mut items: Vec<ListItem> = Vec::new();
    for (i, s) in app.codex_sessions.iter().enumerate() {
        let selected = i == app.codex_sessions_index;
        let project = s
            .project
            .rsplit('/')
            .next()
            .filter(|p| !p.is_empty())
            .unwrap_or("unknown");
        let provider = if s.model_provider.is_empty() {
            "unknown"
        } else {
            &s.model_provider
        };
        let mut spans = vec![
            Span::raw(s.title.clone()),
            Span::raw("  "),
            if selected {
                Span::raw(format!("[{project}]"))
            } else {
                Span::styled(format!("[{project}]"), t.dim_style())
            },
            Span::raw("  "),
            if selected {
                Span::raw(provider.to_string())
            } else {
                Span::styled(provider.to_string(), t.dim_style())
            },
            Span::raw("  "),
            Span::styled(s.model.clone(), t.key_style()),
        ];
        append_session_token_spans(&mut spans, &s.token_usage.to_token_usage(), selected, t);
        items.push(ListItem::new(Line::from(spans)));
    }
    if items.is_empty() {
        items.push(ListItem::new(Line::from(Span::styled(
            "No sessions",
            t.placeholder_style(),
        ))));
    }

    let selected = (!app.codex_sessions.is_empty()).then_some(app.codex_sessions_index);
    let list = List::new(items)
        .block(block(crumb_title(app, "Codex Sessions")))
        .highlight_style(t.selected_row_style());
    render_list(frame, list, chunks[0], selected);

    let help = help_paragraph(
        "Up/Down: select  Enter/v: view  e: export  E: batch export  p: switch provider  d: delete  r: refresh  q/Esc: back",
    );
    frame.render_widget(help, chunks[1]);
}

fn draw_pi_sessions(frame: &mut Frame, app: &app::App, area: Rect) {
    let t = theme();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(2)].as_ref())
        .split(area);

    let mut items: Vec<ListItem> = Vec::new();
    for (i, session) in app.pi_sessions.iter().enumerate() {
        let selected = i == app.pi_sessions_index;
        let project = session
            .project
            .rsplit(['/', '\\'])
            .next()
            .filter(|part| !part.is_empty())
            .unwrap_or("unknown");
        let mut spans = vec![
            Span::raw(session.title.clone()),
            Span::raw("  "),
            if selected {
                Span::raw(format!("[{project}]"))
            } else {
                Span::styled(format!("[{project}]"), t.dim_style())
            },
            Span::raw("  "),
            Span::styled(session.model.clone(), t.key_style()),
            Span::raw("  "),
            if selected {
                Span::raw(format!("{} messages", session.message_count))
            } else {
                Span::styled(format!("{} messages", session.message_count), t.dim_style())
            },
        ];
        append_session_token_spans(
            &mut spans,
            &session.token_usage.to_token_usage(),
            selected,
            t,
        );
        items.push(ListItem::new(Line::from(spans)));
    }
    if items.is_empty() {
        items.push(ListItem::new(Line::from(Span::styled(
            "No Pi sessions",
            t.placeholder_style(),
        ))));
    }

    let selected = (!app.pi_sessions.is_empty()).then_some(app.pi_sessions_index);
    let list = List::new(items)
        .block(block(crumb_title(app, "Pi Sessions")))
        .highlight_style(t.selected_row_style());
    render_list(frame, list, chunks[0], selected);

    let help = help_paragraph(
        "Up/Down: select  Enter/v: view  e: export  E: batch export  d: delete  r: refresh  q/Esc: back",
    );
    frame.render_widget(help, chunks[1]);
}

fn draw_hermes_sessions(frame: &mut Frame, app: &app::App, area: Rect) {
    let t = theme();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(2)].as_ref())
        .split(area);

    let mut items: Vec<ListItem> = Vec::new();
    for (i, session) in app.hermes_sessions.iter().enumerate() {
        let selected = i == app.hermes_sessions_index;
        let project = session
            .project
            .rsplit(['/', '\\'])
            .next()
            .filter(|part| !part.is_empty())
            .unwrap_or("unknown");
        let mut spans = vec![
            Span::raw(session.title.clone()),
            Span::raw("  "),
            if selected {
                Span::raw(format!("[{project}]"))
            } else {
                Span::styled(format!("[{project}]"), t.dim_style())
            },
            Span::raw("  "),
            Span::styled(session.source.clone(), t.key_style()),
            Span::raw("  "),
            Span::styled(session.model.clone(), t.key_style()),
            Span::raw("  "),
            if selected {
                Span::raw(format!("{} messages", session.message_count))
            } else {
                Span::styled(format!("{} messages", session.message_count), t.dim_style())
            },
        ];
        append_session_token_spans(
            &mut spans,
            &session.token_usage.to_token_usage(),
            selected,
            t,
        );
        items.push(ListItem::new(Line::from(spans)));
    }
    if items.is_empty() {
        items.push(ListItem::new(Line::from(Span::styled(
            "No Hermes sessions",
            t.placeholder_style(),
        ))));
    }

    let selected = (!app.hermes_sessions.is_empty()).then_some(app.hermes_sessions_index);
    let list = List::new(items)
        .block(block(crumb_title(app, "Hermes Sessions")))
        .highlight_style(t.selected_row_style());
    render_list(frame, list, chunks[0], selected);

    // Read-only on purpose: `hermes sessions` owns deletion.
    let help = help_paragraph(
        "Up/Down: select  Enter/v: view  e: export  E: batch export  r: refresh  q/Esc: back",
    );
    frame.render_widget(help, chunks[1]);
}

fn draw_dsh_sessions(frame: &mut Frame, app: &app::App, area: Rect) {
    let t = theme();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(2)].as_ref())
        .split(area);

    let mut items: Vec<ListItem> = Vec::new();
    for (i, session) in app.dsh_sessions.iter().enumerate() {
        let selected = i == app.dsh_sessions_index;
        let project = session
            .project
            .rsplit(['/', '\\'])
            .next()
            .filter(|part| !part.is_empty())
            .unwrap_or("unknown");
        let model = if session.model_provider.is_empty() {
            session.model.clone()
        } else {
            format!("{}/{}", session.model_provider, session.model)
        };
        let mut spans = vec![
            Span::raw(session.title.clone()),
            Span::raw("  "),
            if selected {
                Span::raw(format!("[{project}]"))
            } else {
                Span::styled(format!("[{project}]"), t.dim_style())
            },
            Span::raw("  "),
            Span::styled(model, t.key_style()),
        ];
        append_session_token_spans(
            &mut spans,
            &session.token_usage.to_token_usage(),
            selected,
            t,
        );
        items.push(ListItem::new(Line::from(spans)));
    }
    if items.is_empty() {
        items.push(ListItem::new(Line::from(Span::styled(
            "No Dsh sessions",
            t.placeholder_style(),
        ))));
    }

    let selected = (!app.dsh_sessions.is_empty()).then_some(app.dsh_sessions_index);
    let list = List::new(items)
        .block(block(crumb_title(app, "Dsh Sessions")))
        .highlight_style(t.selected_row_style());
    render_list(frame, list, chunks[0], selected);

    let help = help_paragraph(
        "Up/Down: select  Enter/v: view  e: export  E: batch export  d: delete  r: refresh  q/Esc: back",
    );
    frame.render_widget(help, chunks[1]);
}

fn draw_omp_sessions(frame: &mut Frame, app: &app::App, area: Rect) {
    let t = theme();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(2)].as_ref())
        .split(area);

    let mut items: Vec<ListItem> = Vec::new();
    for (i, session) in app.omp_sessions.iter().enumerate() {
        let selected = i == app.omp_sessions_index;
        let project = session
            .project
            .rsplit(['/', '\\'])
            .next()
            .filter(|part| !part.is_empty())
            .unwrap_or("unknown");
        let model = if session.model_provider.is_empty() {
            session.model.clone()
        } else {
            format!("{}/{}", session.model_provider, session.model)
        };
        let mut spans = vec![
            Span::raw(session.title.clone()),
            Span::raw("  "),
            if selected {
                Span::raw(format!("[{project}]"))
            } else {
                Span::styled(format!("[{project}]"), t.dim_style())
            },
            Span::raw("  "),
            Span::styled(model, t.key_style()),
            Span::raw("  "),
            if selected {
                Span::raw(format!("{} messages", session.message_count))
            } else {
                Span::styled(format!("{} messages", session.message_count), t.dim_style())
            },
        ];
        append_session_token_spans(
            &mut spans,
            &session.token_usage.to_token_usage(),
            selected,
            t,
        );
        items.push(ListItem::new(Line::from(spans)));
    }
    if items.is_empty() {
        items.push(ListItem::new(Line::from(Span::styled(
            "No OMP sessions",
            t.placeholder_style(),
        ))));
    }

    let selected = (!app.omp_sessions.is_empty()).then_some(app.omp_sessions_index);
    let list = List::new(items)
        .block(block(crumb_title(app, "OMP Sessions")))
        .highlight_style(t.selected_row_style());
    render_list(frame, list, chunks[0], selected);

    let help = help_paragraph(
        "Up/Down: select  Enter/v: view  e: export  E: batch export  d: delete  r: refresh  q/Esc: back",
    );
    frame.render_widget(help, chunks[1]);
}

fn draw_session_export(frame: &mut Frame, app: &app::App, area: Rect) {
    use droidgear_core::session_export::{SessionExportRole, SessionExportSortOrder};

    let t = theme();
    let Some(ref state) = app.session_export else {
        return;
    };

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints(
            [
                Constraint::Length(4),
                Constraint::Min(0),
                Constraint::Length(3),
            ]
            .as_ref(),
        )
        .split(area);

    let sort_str = match state.sort_order {
        SessionExportSortOrder::Asc => "Oldest->Newest",
        SessionExportSortOrder::Desc => "Newest->Oldest",
    };
    let role_str = match state.role_filter {
        None => "All",
        Some(SessionExportRole::User) => "User",
        Some(SessionExportRole::Assistant) => "Assistant",
        Some(SessionExportRole::Tool) => "Tool",
        Some(SessionExportRole::System) => "System",
    };
    let kw_str = if state.keyword.trim().is_empty() {
        "(none)"
    } else {
        state.keyword.trim()
    };
    let flag = |b: bool| if b { "on" } else { "off" };

    let summary_lines = vec![
        Line::from(vec![
            Span::styled("Filter [/]: ", t.dim_style()),
            Span::styled(kw_str.to_string(), t.key_style()),
            Span::raw("   "),
            Span::styled("Role [f]: ", t.dim_style()),
            Span::styled(role_str, t.key_style()),
            Span::raw("   "),
            Span::styled("Order [o]: ", t.dim_style()),
            Span::styled(sort_str, t.key_style()),
        ]),
        Line::from(vec![
            Span::styled("Meta [m]: ", t.dim_style()),
            Span::raw(flag(state.include_metadata)),
            Span::raw("   "),
            Span::styled("Thinking [t]: ", t.dim_style()),
            Span::raw(flag(state.include_thinking)),
            Span::raw("   "),
            Span::styled("Tools [w]: ", t.dim_style()),
            Span::raw(flag(state.include_tools)),
            Span::raw("   "),
            Span::styled("Active-only [b]: ", t.dim_style()),
            Span::raw(flag(state.only_active)),
        ]),
    ];

    let header_title = format!(
        "Export {} Session · {} ({}/{} msgs, {} turns)",
        state.session.tool.display_name(),
        state.session.title,
        state.exported_count(),
        state.session.messages.len(),
        state.session.total_turns
    );
    let summary_widget = Paragraph::new(summary_lines).block(block(header_title));
    frame.render_widget(summary_widget, chunks[0]);

    let displayed = state.displayed_messages();
    let mut items: Vec<ListItem> = Vec::with_capacity(displayed.len().max(1));
    for (pos, msg) in displayed.iter().enumerate() {
        let is_cursor = pos == state.cursor;
        let is_checked = state.selected_indices.contains(&msg.index);
        let mark = if is_checked { "[x] " } else { "[ ] " };
        let role_label = msg.role.label(&msg.raw_role);
        let preview = msg.preview_line(72);

        let mut spans = vec![
            Span::styled(
                mark,
                if is_checked {
                    t.success_fg_style()
                } else {
                    t.dim_style()
                },
            ),
            Span::styled(format!("#{:<3} ", msg.index + 1), t.dim_style()),
            Span::styled(format!("[T{}] ", msg.turn_index), t.key_style()),
            Span::styled(
                format!("{:<11} ", role_label),
                if is_cursor {
                    Style::default().add_modifier(Modifier::BOLD)
                } else {
                    t.key_style()
                },
            ),
            Span::raw(preview),
        ];
        if !msg.is_active {
            spans.push(Span::styled("  (inactive)", t.warning_fg_style()));
        }
        items.push(ListItem::new(Line::from(spans)));
    }
    if items.is_empty() {
        items.push(ListItem::new(Line::from(Span::styled(
            "No messages match current filters",
            t.placeholder_style(),
        ))));
    }

    let selected = (!displayed.is_empty()).then_some(state.cursor);
    let list = List::new(items)
        .block(block(format!("Messages ({} shown)", displayed.len())))
        .highlight_style(t.selected_row_style());
    render_list(frame, list, chunks[1], selected);

    let help = help_paragraph(
        "Space: toggle  a/x/i: all/none/invert  F: select filtered  1/3/5/0: last 1/3/5/10 turns  n/N: custom turns/msgs\n/: search  f: role  o: sort  m/t/w/b: meta/think/tools/active  p: preview  Enter/s: export .md  q/Esc: back",
    );
    frame.render_widget(help, chunks[2]);
}

fn draw_session_batch_export(frame: &mut Frame, app: &app::App, area: Rect) {
    use droidgear_core::session_export::{SessionExportRole, SessionExportSortOrder};

    let t = theme();
    let Some(ref state) = app.session_batch_export else {
        return;
    };

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints(
            [
                Constraint::Length(4),
                Constraint::Min(0),
                Constraint::Length(3),
            ]
            .as_ref(),
        )
        .split(area);

    let sort_str = match state.sort_order {
        SessionExportSortOrder::Asc => "Oldest->Newest",
        SessionExportSortOrder::Desc => "Newest->Oldest",
    };
    let role_str = match state.role_filter {
        None => "All",
        Some(SessionExportRole::User) => "User",
        Some(SessionExportRole::Assistant) => "Assistant",
        Some(SessionExportRole::Tool) => "Tool",
        Some(SessionExportRole::System) => "System",
    };
    let kw_str = if state.keyword.trim().is_empty() {
        "(none)"
    } else {
        state.keyword.trim()
    };
    let proj_str = state.project_filter.as_deref().unwrap_or("All");
    let model_str = state.model_filter.as_deref().unwrap_or("All");
    let src_str = state.source_filter.as_deref().unwrap_or("All");
    let turns_str = state
        .recent_turns
        .map(|n| format!("last {n} turns"))
        .unwrap_or_else(|| "all msgs".to_string());
    let flag = |b: bool| if b { "on" } else { "off" };

    let summary_lines = vec![
        Line::from(vec![
            Span::styled("Filter [/]: ", t.dim_style()),
            Span::styled(kw_str.to_string(), t.key_style()),
            Span::raw("  "),
            Span::styled("Proj [P]: ", t.dim_style()),
            Span::styled(proj_str.to_string(), t.key_style()),
            Span::raw("  "),
            Span::styled("Model [M]: ", t.dim_style()),
            Span::styled(model_str.to_string(), t.key_style()),
            Span::raw("  "),
            Span::styled("Src [S]: ", t.dim_style()),
            Span::styled(src_str.to_string(), t.key_style()),
            Span::raw("  "),
            Span::styled("HideEmpty [h]: ", t.dim_style()),
            Span::raw(flag(state.hide_empty)),
        ]),
        Line::from(vec![
            Span::styled("Order [o]: ", t.dim_style()),
            Span::styled(sort_str, t.key_style()),
            Span::raw("  "),
            Span::styled("Role [f]: ", t.dim_style()),
            Span::styled(role_str, t.key_style()),
            Span::raw("  "),
            Span::styled("Scope [n]: ", t.dim_style()),
            Span::styled(turns_str, t.key_style()),
            Span::raw("  "),
            Span::styled("Meta/Think/Tools/Active [m/t/w/b]: ", t.dim_style()),
            Span::raw(format!(
                "{}/{}/{}/{}",
                flag(state.include_metadata),
                flag(state.include_thinking),
                flag(state.include_tools),
                flag(state.only_active)
            )),
        ]),
    ];

    let selected_total = state
        .items
        .iter()
        .filter(|i| state.selected_uids.contains(&i.uid))
        .count();
    let filtered = state.filtered_items();

    let header_title = format!(
        "Batch Export {} Sessions ({}/{} selected, {} shown)",
        state.tool.display_name(),
        selected_total,
        state.items.len(),
        filtered.len()
    );
    frame.render_widget(
        Paragraph::new(summary_lines).block(block(header_title)),
        chunks[0],
    );

    let mut items: Vec<ListItem> = Vec::with_capacity(filtered.len().max(1));
    for item in &filtered {
        let is_checked = state.selected_uids.contains(&item.uid);
        let mark = if is_checked { "[x] " } else { "[ ] " };
        let project = item
            .project
            .rsplit(['/', '\\'])
            .next()
            .filter(|s| !s.is_empty())
            .unwrap_or("-");
        let mut spans = vec![
            Span::styled(
                mark,
                if is_checked {
                    t.success_fg_style()
                } else {
                    t.dim_style()
                },
            ),
            Span::raw(item.title.clone()),
            Span::raw("  "),
            Span::styled(format!("[{project}]"), t.dim_style()),
            Span::raw("  "),
            Span::styled(
                format!("[{}]", format_epoch_minutes(item.modified_at)),
                t.dim_style(),
            ),
        ];
        if let Some(ref src) = item.source {
            spans.push(Span::raw("  "));
            spans.push(Span::styled(src.clone(), t.key_style()));
        }
        if !item.model.is_empty() {
            spans.push(Span::raw("  "));
            spans.push(Span::styled(item.model.clone(), t.key_style()));
        }
        items.push(ListItem::new(Line::from(spans)));
    }
    if items.is_empty() {
        items.push(ListItem::new(Line::from(Span::styled(
            "No sessions match current filters",
            t.placeholder_style(),
        ))));
    }

    let selected = (!filtered.is_empty()).then_some(state.cursor);
    let list = List::new(items)
        .block(block("Sessions"))
        .highlight_style(t.selected_row_style());
    render_list(frame, list, chunks[1], selected);

    let help = help_paragraph(
        "Space: toggle  a/x/i: all/none/invert  5/0/N: latest 5/10/N sessions  /: search  P/M/S/h: project/model/source/empty\no: sort  f: role  n: turns limit  m/t/w/b: meta/think/tools/active  Enter/s: export to dir  q/Esc: back",
    );
    frame.render_widget(help, chunks[2]);
}

fn draw_specs(frame: &mut Frame, app: &app::App, area: Rect) {
    let t = theme();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(2)].as_ref())
        .split(area);

    let mut items: Vec<ListItem> = Vec::new();
    for s in app.specs.iter() {
        items.push(ListItem::new(Line::from(Span::raw(s.name.clone()))));
    }
    if items.is_empty() {
        items.push(ListItem::new(Line::from(Span::styled(
            "No specs",
            t.placeholder_style(),
        ))));
    }

    let selected = (!app.specs.is_empty()).then_some(app.specs_index);
    let list = List::new(items)
        .block(block(crumb_title(app, "Specs")))
        .highlight_style(t.selected_row_style());
    render_list(frame, list, chunks[0], selected);

    let help = help_paragraph("Up/Down: select  Enter/e: edit  d: delete  r: refresh  q/Esc: back");
    frame.render_widget(help, chunks[1]);
}

fn draw_channels(frame: &mut Frame, app: &app::App, area: Rect) {
    let t = theme();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(2)].as_ref())
        .split(area);

    let mut items: Vec<ListItem> = Vec::new();
    for (i, c) in app.channels.iter().enumerate() {
        let selected = i == app.channels_index;
        let enabled = if c.enabled { "on" } else { "off" };
        if selected {
            let enabled_style = if c.enabled {
                t.success_fg_style()
            } else {
                t.warning_fg_style()
            };
            items.push(ListItem::new(Line::from(vec![
                Span::raw(c.name.clone()),
                Span::raw("  "),
                Span::styled(format!("[{enabled}]"), enabled_style),
                Span::raw("  "),
                Span::raw(c.base_url.clone()),
            ])));
        } else {
            let enabled_style = if c.enabled {
                t.success_fg_style()
            } else {
                t.warning_fg_style()
            };
            items.push(ListItem::new(Line::from(vec![
                Span::raw(c.name.clone()),
                Span::raw("  "),
                Span::styled(format!("[{enabled}]"), enabled_style),
                Span::raw("  "),
                Span::styled(c.base_url.clone(), t.dim_style()),
            ])));
        }
    }
    if items.is_empty() {
        items.push(ListItem::new(Line::from(Span::styled(
            "No channels",
            t.placeholder_style(),
        ))));
    }

    let selected = (!app.channels.is_empty()).then_some(app.channels_index);
    let list = List::new(items)
        .block(block("Channels"))
        .highlight_style(t.selected_row_style());
    render_list(frame, list, chunks[0], selected);

    let help = help_paragraph(
        "Up/Down: select  Enter/e: open  n: new  t: toggle  d: delete  E: raw list  A: raw auth  r: refresh  q/Esc: back",
    );
    frame.render_widget(help, chunks[1]);
}

fn draw_channels_edit(frame: &mut Frame, app: &app::App, area: Rect) {
    let t = theme();
    let Some(channel) = app.channels_edit_draft.as_ref() else {
        let p = Paragraph::new(vec![Line::from(Span::styled(
            "No channel loaded",
            t.warning_style(),
        ))])
        .block(block("Channel"))
        .wrap(Wrap { trim: true });
        frame.render_widget(p, area);
        return;
    };

    let channel_type = match channel.channel_type {
        droidgear_core::channel::ChannelType::NewApi => "new-api",
        droidgear_core::channel::ChannelType::Sub2Api => "sub-2-api",
        droidgear_core::channel::ChannelType::CliProxyApi => "cli-proxy-api",
        droidgear_core::channel::ChannelType::Ollama => "ollama",
        droidgear_core::channel::ChannelType::LmStudio => "lm-studio",
        droidgear_core::channel::ChannelType::General => "general",
        droidgear_core::channel::ChannelType::DeepSeek => "deep-seek",
    };

    let uses_api_key = matches!(
        channel.channel_type,
        droidgear_core::channel::ChannelType::CliProxyApi
            | droidgear_core::channel::ChannelType::Ollama
            | droidgear_core::channel::ChannelType::LmStudio
            | droidgear_core::channel::ChannelType::General
            | droidgear_core::channel::ChannelType::DeepSeek
    );
    let enabled = if channel.enabled { "yes" } else { "no" };
    let api_key_set = !app.channels_edit_api_key.trim().is_empty();
    let password_set = !app.channels_edit_password.trim().is_empty();

    let mut fields: Vec<(&str, String)> = vec![
        ("Name", not_set_if_blank(&channel.name)),
        ("Type", channel_type.to_string()),
        ("Base URL", not_set_if_blank(&channel.base_url)),
        ("Enabled", enabled.to_string()),
    ];

    if uses_api_key {
        fields.push((
            "API Key",
            if api_key_set {
                "********".to_string()
            } else {
                "(not set)".to_string()
            },
        ));
    } else {
        fields.push(("Username", app.channels_edit_username.clone()));
        fields.push((
            "Password",
            if password_set {
                "********".to_string()
            } else {
                "(not set)".to_string()
            },
        ));
    }

    let mut items: Vec<ListItem> = Vec::new();
    for (i, (label, value)) in fields.into_iter().enumerate() {
        let selected = i == app.channels_edit_field_index;
        let line = if selected {
            Line::from(format!("{label:>16}: {value}"))
        } else {
            let custom_style = match label {
                "API Key" | "Password" if value == "********" => Some(t.success_fg_style()),
                _ => None,
            };
            field_line_custom(label, &value, 16, custom_style)
        };
        items.push(ListItem::new(line));
    }

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(2)].as_ref())
        .split(area);

    let title = if channel.name.trim().is_empty() {
        "Channel: (new)".to_string()
    } else {
        format!("Channel: {}", channel.name)
    };
    let list = List::new(items)
        .block(block(title))
        .highlight_style(t.selected_row_style());
    render_list(frame, list, chunks[0], Some(app.channels_edit_field_index));

    let help = help_paragraph("Up/Down: select  Enter/e: edit/toggle  s: save  q/Esc: back");
    frame.render_widget(help, chunks[1]);
}

fn draw_profile_list<'a>(
    frame: &mut Frame,
    area: Rect,
    title: &str,
    profiles: impl Iterator<Item = (&'a str, &'a str)>,
    active_id: Option<&str>,
    selected_index: usize,
    help_text: &str,
) {
    let t = theme();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(2)].as_ref())
        .split(area);

    let mut has_profiles = false;
    let mut items: Vec<ListItem> = Vec::new();
    for (name, id) in profiles {
        has_profiles = true;
        let active_tag = if active_id.is_some_and(|a| a == id) {
            " *"
        } else {
            ""
        };
        if active_tag.is_empty() {
            items.push(ListItem::new(Line::from(Span::raw(name.to_string()))));
        } else {
            items.push(ListItem::new(Line::from(vec![
                Span::styled(name.to_string(), t.success_fg_style()),
                Span::styled(active_tag.to_string(), t.success_style()),
            ])));
        }
    }
    if items.is_empty() {
        items.push(ListItem::new(Line::from(Span::styled(
            "No profiles",
            t.placeholder_style(),
        ))));
    }

    let selected = has_profiles.then_some(selected_index);
    let list = List::new(items)
        .block(block(title))
        .highlight_style(t.selected_row_style());
    render_list(frame, list, chunks[0], selected);

    let help = help_paragraph(help_text);
    frame.render_widget(help, chunks[1]);
}

fn draw_modal(frame: &mut Frame, app: &app::App) {
    let t = theme();
    let Some(modal) = app.modal.as_ref() else {
        return;
    };
    let is_baizhi = matches!(
        modal,
        app::Modal::Confirm {
            action: app::ConfirmAction::McpAddBaizhi,
            ..
        }
    );
    let area = if is_baizhi {
        centered_rect(95, 85, frame.area())
    } else {
        centered_rect(70, 30, frame.area())
    };
    frame.render_widget(Clear, area);
    match modal {
        app::Modal::Confirm { message, .. } => {
            let mut text = if is_baizhi {
                message.lines().map(Line::from).collect::<Vec<_>>()
            } else {
                vec![Line::from(message.as_str())]
            };
            text.push(Line::from(""));
            text.push(hint_line("y/Enter: yes  n/Esc: no"));
            let block = block("Confirm")
                .border_style(t.warning_style())
                .title_style(t.warning_style());
            let p = Paragraph::new(text)
                .block(block)
                .wrap(Wrap { trim: false })
                .style(t.modal_style());
            frame.render_widget(p, area);
        }
        app::Modal::Input {
            title,
            value,
            cursor,
            is_secret,
            ..
        } => {
            let body = if *is_secret {
                "*".repeat(value.chars().count())
            } else {
                value.clone()
            };

            let block = block(title.as_str())
                .border_style(t.focused_border_style())
                .style(t.modal_style());
            let inner = block.inner(area);
            frame.render_widget(block, area);

            let input_area = Rect {
                x: inner.x,
                y: inner.y,
                width: inner.width,
                height: 1,
            };
            let hint_area = Rect {
                x: inner.x,
                y: inner.y.saturating_add(2),
                width: inner.width,
                height: 1,
            };

            let body_len = body.chars().count();
            let cursor = (*cursor).min(body_len);
            let cursor_byte = byte_index_for_char(&body, cursor);

            let view_width = input_area.width as usize;
            let total_width = Span::raw(body.as_str()).width();
            let cursor_col = Span::raw(&body[..cursor_byte]).width();
            let mut effective_cursor_col = cursor_col;
            if cursor == body_len
                && total_width >= view_width
                && total_width > 0
                && cursor_col == total_width
            {
                // When the cursor is at EOF and there's no extra room to render the cell after the
                // last character, place it on the last visible cell (like most terminal inputs).
                effective_cursor_col = total_width.saturating_sub(1);
            }

            // Keep the cursor roughly 1/3 into the viewport so you can still see some trailing text.
            let target_x = view_width / 3;
            let max_scroll = total_width.saturating_sub(view_width);
            let scroll_x = effective_cursor_col
                .saturating_sub(target_x)
                .min(max_scroll)
                .min(u16::MAX as usize) as u16;

            let input = Paragraph::new(Line::from(Span::raw(body)))
                .style(t.modal_style())
                .scroll((0, scroll_x));
            frame.render_widget(input, input_area);

            let hint = Paragraph::new(vec![hint_line(
                "Left/Right: move  Backspace: delete  Enter: confirm  Esc: cancel",
            )])
            .style(t.modal_style())
            .wrap(Wrap { trim: true });
            frame.render_widget(hint, hint_area);

            if input_area.width > 0 {
                let scroll_x_usize = scroll_x as usize;
                let cursor_x = effective_cursor_col
                    .saturating_sub(scroll_x_usize)
                    .min(view_width.saturating_sub(1));
                frame.set_cursor_position(Position {
                    x: input_area.x.saturating_add(cursor_x as u16),
                    y: input_area.y,
                });
            }
        }
        app::Modal::Select {
            title,
            options,
            index,
            action,
        } => {
            let mut lines: Vec<Line> = Vec::new();
            if options.is_empty() {
                lines.push(Line::from("(no options)"));
            } else {
                for (i, opt) in options.iter().enumerate() {
                    let mut style = Style::default();
                    if i == *index {
                        style = t.selected_style();
                    }
                    lines.push(Line::from(Span::styled(opt.clone(), style)));
                }
            }
            lines.push(Line::from(""));
            let hint = if matches!(action, app::SelectAction::GoToNav) {
                format!(
                    "Up/Down: select  type: filter ({})  Enter: confirm  Esc: cancel",
                    if app.modal_filter.is_empty() {
                        "none".to_string()
                    } else {
                        app.modal_filter.clone()
                    }
                )
            } else {
                "Up/Down: select  Enter: confirm  Esc: cancel".to_string()
            };
            lines.push(hint_line(&hint));
            let block = block(title.as_str()).border_style(t.focused_border_style());
            let p = Paragraph::new(lines)
                .block(block)
                .wrap(Wrap { trim: false })
                .style(t.modal_style());
            frame.render_widget(p, area);
        }
        app::Modal::MultiSelect {
            title,
            options,
            selected,
            index,
            ..
        } => {
            let mut lines: Vec<Line> = Vec::new();
            for (i, opt) in options.iter().enumerate() {
                let checked = if i < selected.len() && selected[i] {
                    "[x]"
                } else {
                    "[ ]"
                };
                let prefix = if i == *index { "▸" } else { " " };
                let line = if i == *index {
                    Line::from(vec![Span::styled(
                        format!("{} {} {}", prefix, checked, opt),
                        t.selected_style(),
                    )])
                } else {
                    Line::from(vec![Span::raw(format!("  {} {}", checked, opt))])
                };
                lines.push(line);
            }
            lines.push(Line::from(""));
            lines.push(hint_line(
                "Up/Down: move  Space/Enter: toggle  a: all  x: clear  Tab/c: confirm  Esc: cancel",
            ));
            let block = block(title.as_str()).border_style(t.focused_border_style());
            let p = Paragraph::new(lines)
                .block(block)
                .wrap(Wrap { trim: false })
                .style(t.modal_style());
            frame.render_widget(p, area);
        }
    }
}

fn draw_toast(frame: &mut Frame, toast: &app::Toast) {
    let t = theme();
    let area = Rect {
        x: 0,
        y: frame.area().height.saturating_sub(1),
        width: frame.area().width,
        height: 1,
    };
    let style = if toast.is_error {
        t.error_style()
    } else {
        t.success_style()
    };
    let p = Paragraph::new(Line::from(Span::styled(&toast.message, style)))
        .block(Block::default().borders(Borders::NONE));
    frame.render_widget(p, area);
}

fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints(
            [
                Constraint::Percentage((100 - percent_y) / 2),
                Constraint::Percentage(percent_y),
                Constraint::Percentage((100 - percent_y) / 2),
            ]
            .as_ref(),
        )
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints(
            [
                Constraint::Percentage((100 - percent_x) / 2),
                Constraint::Percentage(percent_x),
                Constraint::Percentage((100 - percent_x) / 2),
            ]
            .as_ref(),
        )
        .split(popup_layout[1])[1]
}

fn draw_missions(frame: &mut Frame, app: &app::App, area: Rect) {
    let t = theme();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(2)].as_ref())
        .split(area);

    let not_set = "(not set)";
    let fields: Vec<(&str, String)> = vec![
        (
            "Worker Model",
            app.mission_settings
                .worker_model
                .clone()
                .unwrap_or_else(|| not_set.to_string()),
        ),
        (
            "Worker Reasoning",
            app.mission_settings
                .worker_reasoning_effort
                .clone()
                .unwrap_or_else(|| not_set.to_string()),
        ),
        (
            "Validation Model",
            app.mission_settings
                .validation_worker_model
                .clone()
                .unwrap_or_else(|| not_set.to_string()),
        ),
        (
            "Validation Reasoning",
            app.mission_settings
                .validation_worker_reasoning_effort
                .clone()
                .unwrap_or_else(|| not_set.to_string()),
        ),
    ];

    let mut items: Vec<ListItem> = Vec::new();
    for (i, (label, value)) in fields.into_iter().enumerate() {
        let selected = i == app.mission_field_index;
        let line = if selected {
            Line::from(format!("{label:>22}: {value}"))
        } else {
            field_line(label, &value, 22)
        };
        items.push(ListItem::new(line));
    }

    let list = List::new(items)
        .block(block(crumb_title(app, "Missions")))
        .highlight_style(t.selected_row_style());
    render_list(frame, list, chunks[0], Some(app.mission_field_index));

    let help = help_paragraph("Up/Down: select  Enter/e: edit  r: refresh  q/Esc: back");
    frame.render_widget(help, chunks[1]);
}

fn draw_pi_profiles(frame: &mut Frame, app: &app::App, area: Rect) {
    let t = theme();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(4), Constraint::Min(0)].as_ref())
        .split(area);

    let default_model = match app.pi_settings.as_ref() {
        Some(s) if s.default_provider.is_some() || s.default_model.is_some() => {
            let p = s.default_provider.as_deref().unwrap_or("(auto)");
            let m = s.default_model.as_deref().unwrap_or("(auto)");
            let level = s
                .default_thinking_level
                .as_deref()
                .map(|l| format!(" [{l}]"))
                .unwrap_or_default();
            format!("{p} / {m}{level}")
        }
        _ => "(automatic)".to_string(),
    };

    let subs_summary = match app.pi_subscriptions.as_ref() {
        Some(status) => {
            let connected: Vec<&str> = status
                .items
                .iter()
                .filter(|item| {
                    !matches!(
                        item.state,
                        droidgear_core::pi_subscriptions::PiSubscriptionAuthState::NotConfigured
                    )
                })
                .map(|item| item.provider_id.as_str())
                .collect();
            if connected.is_empty() {
                "none configured (press S/u to sign in)".to_string()
            } else {
                connected.join(", ")
            }
        }
        None => "(loading...)".to_string(),
    };

    let summary = Paragraph::new(vec![
        Line::from(vec![
            Span::styled("Default Model : ", t.dim_style()),
            Span::raw(default_model),
        ]),
        Line::from(vec![
            Span::styled("Subscriptions : ", t.dim_style()),
            Span::styled(subs_summary, t.key_style()),
        ]),
    ])
    .block(block("Pi Global (settings.json / auth.json)"));
    frame.render_widget(summary, chunks[0]);

    let active = app.pi_active_id.as_deref();
    let selected_index = app.pi_index;
    draw_profile_list(
        frame,
        chunks[1],
        "Pi Profiles",
        app.pi_profiles
            .iter()
            .map(|p| (p.name.as_str(), p.id.as_str())),
        active,
        selected_index,
        "Up/Down: select  Enter/e: open  S/u: subscriptions  a: apply  n: new  c: copy  d: del  D/M/T/x: defaults  r: refresh  q/Esc: back",
    );
}

fn draw_pi_subscriptions(frame: &mut Frame, app: &app::App, area: Rect) {
    use droidgear_core::pi_subscriptions::{PiSubscriptionAuthKind, PiSubscriptionAuthState};

    let t = theme();
    let Some(status) = app.pi_subscriptions.as_ref() else {
        let p = Paragraph::new(vec![Line::from(Span::styled(
            "Loading Pi subscriptions...",
            t.placeholder_style(),
        ))])
        .block(block("Pi Subscriptions (auth.json)"));
        frame.render_widget(p, area);
        return;
    };

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints(
            [
                Constraint::Length(4),
                Constraint::Min(0),
                Constraint::Length(5),
                Constraint::Length(2),
            ]
            .as_ref(),
        )
        .split(area);

    let cli_line = if status.cli.installed {
        format!(
            "pi {}",
            status.cli.version.as_deref().unwrap_or("(version unknown)")
        )
    } else {
        "pi CLI not found in PATH".to_string()
    };
    let default_line = match app.pi_settings.as_ref() {
        Some(s) if s.default_provider.is_some() || s.default_model.is_some() => format!(
            "{} / {}",
            s.default_provider.as_deref().unwrap_or("(auto)"),
            s.default_model.as_deref().unwrap_or("(auto)")
        ),
        _ => "(automatic)".to_string(),
    };
    let header = Paragraph::new(vec![
        Line::from(vec![
            Span::styled("CLI / Auth: ", t.dim_style()),
            Span::styled(
                cli_line,
                if status.cli.installed {
                    t.success_fg_style()
                } else {
                    t.error_style()
                },
            ),
            Span::styled(format!("  |  {}", status.auth_path), t.dim_style()),
        ]),
        Line::from(vec![
            Span::styled("Default   : ", t.dim_style()),
            Span::raw(default_line),
        ]),
    ])
    .block(block("Pi Subscriptions (auth.json)"));
    frame.render_widget(header, chunks[0]);

    let mut rows: Vec<ListItem> = Vec::new();
    for catalog in &status.catalog {
        let item = status
            .items
            .iter()
            .find(|entry| entry.provider_id == catalog.provider_id);
        let (state_text, state_style) = match item.map(|e| e.state) {
            Some(PiSubscriptionAuthState::ConnectedOauth) => ("OAuth OK", t.success_fg_style()),
            Some(PiSubscriptionAuthState::OauthAccessExpired) => {
                ("Refresh needed", t.warning_style())
            }
            Some(PiSubscriptionAuthState::ConnectedApiKey) => ("API Key", t.success_fg_style()),
            Some(PiSubscriptionAuthState::ConnectedEnv) => ("Env", t.key_style()),
            Some(PiSubscriptionAuthState::Malformed) => ("Invalid", t.error_style()),
            _ => ("Not set", t.dim_style()),
        };
        let label = match catalog.variant_label.as_deref() {
            Some(v) => format!("{} — {v}", catalog.name),
            None => catalog.name.clone(),
        };
        let kind_tag = match catalog.auth_kind {
            PiSubscriptionAuthKind::Oauth => "OAuth",
            PiSubscriptionAuthKind::ApiKey => "Key",
            PiSubscriptionAuthKind::OauthOrApiKey => "OAuth/Key",
        };
        rows.push(ListItem::new(Line::from(vec![
            Span::raw(format!("{:<32}", label)),
            Span::styled(format!(" {:<28}", catalog.provider_id), t.dim_style()),
            Span::styled(format!(" [{kind_tag:<9}] "), t.dim_style()),
            Span::styled(state_text, state_style),
        ])));
    }

    let selected = (!status.catalog.is_empty()).then_some(app.pi_subscription_index);
    let list = List::new(rows)
        .block(block("Subscription Plans"))
        .highlight_style(t.selected_row_style());
    render_list(frame, list, chunks[1], selected);

    // Detail panel for selected plan
    let mut detail_lines: Vec<Line> = Vec::new();
    if let Some(catalog) = status.catalog.get(app.pi_subscription_index) {
        let item = status
            .items
            .iter()
            .find(|entry| entry.provider_id == catalog.provider_id);
        let models_preview = item
            .map(|e| e.available_models.join(", "))
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| catalog.default_model.clone());
        detail_lines.push(Line::from(vec![
            Span::styled("Models: ", t.dim_style()),
            Span::raw(models_preview),
        ]));
        if catalog.expiry_hint_key.as_deref() == Some("sevenDays") {
            detail_lines.push(Line::from(Span::styled(
                "Note: Google ends sign-in after 7 days. Unpaid Services terms: https://ai.google.dev/gemini-api/terms#unpaid-services",
                t.dim_style(),
            )));
        } else if catalog.expiry_hint_key.as_deref() == Some("noAutoRefresh") {
            detail_lines.push(Line::from(Span::styled(
                "Note: Meta sign-in cannot auto-refresh; sign in again when it expires.",
                t.dim_style(),
            )));
        } else if let Some(prefix) = catalog.key_prefix_hint.as_deref() {
            detail_lines.push(Line::from(Span::styled(
                format!("Note: Plan key prefix is typically {prefix} (not pay-per-use key)."),
                t.dim_style(),
            )));
        }
        if let Some(err) = item.and_then(|e| e.error.as_deref()) {
            detail_lines.push(Line::from(Span::styled(err, t.error_style())));
        } else if item.is_some_and(|e| !e.cli_supported) {
            if let Some(min_ver) = catalog.min_pi_version.as_deref() {
                detail_lines.push(Line::from(Span::styled(
                    format!("Requires Pi CLI >= {min_ver} (run `pi update`)."),
                    t.warning_style(),
                )));
            }
        }
    }
    let detail = Paragraph::new(detail_lines)
        .block(block("Details"))
        .wrap(Wrap { trim: true });
    frame.render_widget(detail, chunks[2]);

    let help = help_paragraph(
        "Up/Down: select  l: login  b: no-browser  k: set key  v: verify  t: test  Enter/m: set default  o: overlay  d/x: logout  r: refresh  q/Esc: back",
    );
    frame.render_widget(help, chunks[3]);
}

fn draw_pi_profile(frame: &mut Frame, app: &app::App, area: Rect) {
    let t = theme();
    let Some(profile) = app.pi_detail.as_ref() else {
        let p = Paragraph::new(vec![Line::from(Span::styled(
            "Failed to load profile",
            t.error_style(),
        ))])
        .block(block("Pi Profile"))
        .wrap(Wrap { trim: true });
        frame.render_widget(p, area);
        return;
    };

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints(
            [
                Constraint::Length(4),
                Constraint::Min(0),
                Constraint::Length(2),
            ]
            .as_ref(),
        )
        .split(area);

    let fields_count = 2usize;
    let in_fields = app.pi_detail_field_index < fields_count;
    let in_providers = !in_fields;

    // Fields section
    let fields: Vec<(&str, String)> = vec![
        ("Name", profile.name.clone()),
        (
            "Description",
            profile
                .description
                .clone()
                .unwrap_or_else(|| "".to_string()),
        ),
    ];

    let mut field_items: Vec<ListItem> = Vec::new();
    for (i, (label, value)) in fields.into_iter().enumerate() {
        let selected = in_fields && i == app.pi_detail_field_index;
        let line = if selected {
            Line::from(format!("{label:>14}: {value}"))
        } else {
            field_line(label, &value, 14)
        };
        field_items.push(ListItem::new(line));
    }
    let field_selected = in_fields.then_some(app.pi_detail_field_index);
    let field_list = List::new(field_items)
        .block(block(format!("Pi Profile: {}", profile.name)))
        .highlight_style(t.selected_row_style());
    render_list(frame, field_list, chunks[0], field_selected);

    // Providers section
    let mut provider_ids: Vec<String> = profile.providers.keys().cloned().collect();
    provider_ids.sort_by_key(|a| a.to_lowercase());

    let mut provider_items: Vec<ListItem> = Vec::new();
    for pid in provider_ids.iter() {
        let model_count = profile
            .providers
            .get(pid)
            .map(|c| c.models.len())
            .unwrap_or(0);
        provider_items.push(ListItem::new(Line::from(vec![
            Span::raw(pid.clone()),
            Span::styled(format!("  ({model_count} models)"), t.dim_style()),
        ])));
    }
    if provider_items.is_empty() {
        provider_items.push(ListItem::new(Line::from(Span::styled(
            "No providers",
            t.placeholder_style(),
        ))));
    }
    let provider_highlight = if in_providers && !provider_ids.is_empty() {
        Some(app.pi_detail_field_index - fields_count)
    } else {
        None
    };
    let provider_list = List::new(provider_items)
        .block(block("Providers"))
        .highlight_style(t.selected_row_style());
    render_list(frame, provider_list, chunks[1], provider_highlight);

    let help = help_paragraph(
        "Up/Down: move  Enter/e: edit field/open provider  p: open provider  n: add provider  i: create from channel  d: del provider  l: load live  a: apply  q/Esc: back",
    );
    frame.render_widget(help, chunks[2]);
}

fn draw_pi_provider(frame: &mut Frame, app: &app::App, area: Rect) {
    let t = theme();
    let Some(profile) = app.pi_detail.as_ref() else {
        let p = Paragraph::new(vec![Line::from(Span::styled(
            "Failed to load profile",
            t.error_style(),
        ))])
        .block(block("Pi Provider"))
        .wrap(Wrap { trim: true });
        frame.render_widget(p, area);
        return;
    };
    let Some(provider_id) = app.pi_current_provider_id() else {
        let p = Paragraph::new(vec![Line::from(Span::styled(
            "No provider selected",
            t.warning_style(),
        ))])
        .block(block("Pi Provider"))
        .wrap(Wrap { trim: true });
        frame.render_widget(p, area);
        return;
    };
    let Some(config) = profile.providers.get(&provider_id) else {
        let p = Paragraph::new(vec![Line::from(Span::styled(
            "Provider not found",
            t.error_style(),
        ))])
        .block(block("Pi Provider"))
        .wrap(Wrap { trim: true });
        frame.render_widget(p, area);
        return;
    };

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints(
            [
                Constraint::Length(5),
                Constraint::Min(0),
                Constraint::Length(2),
            ]
            .as_ref(),
        )
        .split(area);

    let api_key_set = config
        .api_key
        .as_deref()
        .is_some_and(|k| !k.trim().is_empty());
    let is_oauth_sub =
        droidgear_core::pi_subscriptions::is_pi_oauth_subscription_provider(&provider_id);

    let provider_fields: Vec<(&str, String)> = vec![
        (
            "Base URL",
            config.base_url.clone().unwrap_or_else(|| "".to_string()),
        ),
        ("API", config.api.clone().unwrap_or_else(|| "".to_string())),
        (
            "API Key",
            if api_key_set {
                "********".to_string()
            } else if is_oauth_sub {
                "(OAuth via auth.json)".to_string()
            } else {
                "(not set)".to_string()
            },
        ),
        (
            "Name",
            config.name.clone().unwrap_or_else(|| "".to_string()),
        ),
    ];

    let mut field_items: Vec<ListItem> = Vec::new();
    for (i, (label, value)) in provider_fields.into_iter().enumerate() {
        let selected = i == app.pi_provider_field_index;
        let line = if selected {
            Line::from(format!("{label:>14}: {value}"))
        } else {
            let custom_style = match label {
                "API Key" if value == "********" || value == "(OAuth via auth.json)" => {
                    Some(t.success_fg_style())
                }
                _ => None,
            };
            field_line_custom(label, &value, 14, custom_style)
        };
        field_items.push(ListItem::new(line));
    }
    let fields_list = List::new(field_items)
        .block(block(format!("Pi Provider: {provider_id}")))
        .highlight_style(t.selected_row_style());
    render_list(
        frame,
        fields_list,
        chunks[0],
        Some(app.pi_provider_field_index),
    );

    // Models section
    let mut model_items: Vec<ListItem> = Vec::new();
    for m in config.models.iter() {
        model_items.push(ListItem::new(Line::from(Span::raw(m.id.clone()))));
    }
    if model_items.is_empty() {
        model_items.push(ListItem::new(Line::from(Span::styled(
            "No models",
            t.placeholder_style(),
        ))));
    }
    let models_selected = (!config.models.is_empty()).then_some(app.pi_model_index);
    let models_list = List::new(model_items)
        .block(block("Models"))
        .highlight_style(t.selected_row_style());
    render_list(frame, models_list, chunks[1], models_selected);

    let help = help_paragraph(
        "Up/Down: move  Enter/e: edit field  t: test  m: open model  n: add model  d: del model  i: import from channel  q/Esc: back",
    );
    frame.render_widget(help, chunks[2]);
}

fn draw_pi_model(frame: &mut Frame, app: &app::App, area: Rect) {
    let t = theme();
    let Some(profile) = app.pi_detail.as_ref() else {
        let p = Paragraph::new(vec![Line::from(Span::styled(
            "Failed to load profile",
            t.error_style(),
        ))])
        .block(block("Pi Model"))
        .wrap(Wrap { trim: true });
        frame.render_widget(p, area);
        return;
    };
    let Some(provider_id) = app.pi_current_provider_id() else {
        let p = Paragraph::new(vec![Line::from(Span::styled(
            "No provider selected",
            t.warning_style(),
        ))])
        .block(block("Pi Model"))
        .wrap(Wrap { trim: true });
        frame.render_widget(p, area);
        return;
    };
    let Some(provider) = profile.providers.get(&provider_id) else {
        let p = Paragraph::new(vec![Line::from(Span::styled(
            "Provider not found",
            t.error_style(),
        ))])
        .block(block("Pi Model"))
        .wrap(Wrap { trim: true });
        frame.render_widget(p, area);
        return;
    };
    let Some(model) = provider.models.get(app.pi_model_index) else {
        let p = Paragraph::new(vec![Line::from(Span::styled(
            "Model not found",
            t.error_style(),
        ))])
        .block(block("Pi Model"))
        .wrap(Wrap { trim: true });
        frame.render_widget(p, area);
        return;
    };

    let input_text = model.input.iter().any(|t| t == "text");
    let input_image = model.input.iter().any(|t| t == "image");

    let cost_str = match &model.cost {
        Some(c) => format!(
            "in:{} out:{} cr:{} cw:{}",
            c.input, c.output, c.cache_read, c.cache_write
        ),
        None => "(none)".to_string(),
    };

    let json_summary = |value: Option<&serde_json::Value>| match value {
        Some(value) => serde_json::to_string(value).unwrap_or_else(|_| "(invalid)".to_string()),
        None => "(not set)".to_string(),
    };
    let sampling_summary = {
        let params = model.sampling_params.as_ref();
        let by_level = model.sampling_params_by_thinking_level.as_ref();
        if params.is_none() && by_level.is_none() {
            "(not set)".to_string()
        } else {
            let mut parts: Vec<String> = params
                .map(|params| {
                    params
                        .iter()
                        .map(|(key, value)| format!("{key}={value}"))
                        .collect()
                })
                .unwrap_or_default();
            parts.sort();
            if let Some(by_level) = by_level {
                let mut levels: Vec<&String> = by_level.keys().collect();
                levels.sort();
                parts.push(format!(
                    "by-thinking:{}",
                    levels
                        .into_iter()
                        .map(String::as_str)
                        .collect::<Vec<_>>()
                        .join("|")
                ));
            }
            parts.join(" ")
        }
    };

    let fields: Vec<(&str, String)> = vec![
        ("ID", model.id.clone()),
        ("Name", model.name.clone().unwrap_or_else(|| "".to_string())),
        (
            "Reasoning",
            if model.reasoning { "on" } else { "off" }.to_string(),
        ),
        (
            "Input",
            format!(
                "{}{}",
                if input_text { "text" } else { "" },
                if input_image { " image" } else { "" }
            ),
        ),
        ("Context Window", model.context_window.to_string()),
        ("Max Tokens", model.max_tokens.to_string()),
        ("Cost", cost_str),
        (
            "Type",
            model
                .model_type
                .clone()
                .unwrap_or_else(|| "chat".to_string()),
        ),
        ("API", model.api.clone().unwrap_or_else(|| "".to_string())),
        (
            "Base URL",
            model.base_url.clone().unwrap_or_else(|| "".to_string()),
        ),
        ("Input Limits", json_summary(model.input_limits.as_ref())),
        ("Prompt Cache", json_summary(model.prompt_cache.as_ref())),
        ("Sampling", sampling_summary),
    ];

    let mut items: Vec<ListItem> = Vec::new();
    for (i, (label, value)) in fields.into_iter().enumerate() {
        let selected = i == app.pi_model_field_index;
        let line = if selected {
            Line::from(format!("{label:>14}: {value}"))
        } else {
            field_line(label, &value, 14)
        };
        items.push(ListItem::new(line));
    }

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(2)].as_ref())
        .split(area);

    let list = List::new(items)
        .block(block(format!("Pi Model: {}", model.id)))
        .highlight_style(t.selected_row_style());
    render_list(frame, list, chunks[0], Some(app.pi_model_field_index));

    let help = help_paragraph("Up/Down: select  Enter/e: edit/toggle  q/Esc: back");
    frame.render_widget(help, chunks[1]);
}

fn draw_dsh_providers(frame: &mut Frame, app: &app::App, area: Rect) {
    let t = theme();

    // First row is the official DeepSeek route status (not a provider row, so
    // provider selection is offset by one).
    let official_status = if app.dsh_official_api_key_configured {
        "configured"
    } else {
        "missing"
    };
    let mut items: Vec<ListItem> = vec![ListItem::new(Line::from(vec![
        Span::styled("DeepSeek official key", t.dim_style()),
        Span::raw(": "),
        Span::styled(
            official_status,
            if app.dsh_official_api_key_configured {
                t.success_fg_style()
            } else {
                t.warning_fg_style()
            },
        ),
        Span::styled(
            format!("  ({})", app.dsh_official_api_key_env),
            t.dim_style(),
        ),
    ]))];
    for (provider_id, config) in app.dsh_providers.iter() {
        let display = config
            .display_name
            .clone()
            .unwrap_or_else(|| provider_id.clone());
        items.push(ListItem::new(Line::from(vec![
            Span::raw(display),
            Span::styled(format!("  ({} models)", config.models.len()), t.dim_style()),
        ])));
    }
    if app.dsh_providers.is_empty() {
        items.push(ListItem::new(Line::from(Span::styled(
            "No providers",
            t.placeholder_style(),
        ))));
    }

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(3)].as_ref())
        .split(area);

    let profile_label = match app.dsh_active_profile.as_deref() {
        Some(name) => format!("Dsh Providers [profile: {name}]"),
        None => "Dsh Providers [legacy settings.yaml]".to_string(),
    };
    let highlight = (!app.dsh_providers.is_empty()).then_some(app.dsh_index + 1);
    let list = List::new(items)
        .block(block(profile_label.as_str()))
        .highlight_style(t.selected_row_style());
    render_list(frame, list, chunks[0], highlight);

    let help = Paragraph::new(vec![
        help_line(
            "Up/Down: select  Enter/e: open  c: config  o: DeepSeek official key  n: add  i: import",
        ),
        hint_line("d: delete  r: refresh  q/Esc: back"),
    ])
    .style(t.dim_style())
    .block(help_block())
    .wrap(Wrap { trim: true });
    frame.render_widget(help, chunks[1]);
}

fn draw_dsh_provider(frame: &mut Frame, app: &app::App, area: Rect) {
    let t = theme();
    let Some(provider_id) = app.dsh_provider_id.as_deref() else {
        let p = Paragraph::new(vec![Line::from(Span::styled(
            "No provider selected",
            t.warning_style(),
        ))])
        .block(block("Dsh Provider"))
        .wrap(Wrap { trim: true });
        frame.render_widget(p, area);
        return;
    };
    let Some(config) = app.dsh_current_provider() else {
        let p = Paragraph::new(vec![Line::from(Span::styled(
            "Provider not found",
            t.error_style(),
        ))])
        .block(block("Dsh Provider"))
        .wrap(Wrap { trim: true });
        frame.render_widget(p, area);
        return;
    };

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints(
            [
                Constraint::Length(9),
                Constraint::Min(0),
                Constraint::Length(3),
            ]
            .as_ref(),
        )
        .split(area);

    let api_key_env_set = config
        .api_key_env
        .as_deref()
        .is_some_and(|v| !v.trim().is_empty());
    let api_key_value_set = config
        .api_key_env
        .as_deref()
        .is_some_and(|env| app.dsh_credentials.get(env).is_some_and(|v| !v.is_empty()));
    let supports_dev_role = config
        .compat
        .as_ref()
        .and_then(|c| c.supports_developer_role)
        .unwrap_or(false);
    let supports_dev_role_applicable =
        droidgear_core::dsh::supports_developer_role_protocol(config.api.as_deref());

    let fields: Vec<(&str, String)> = vec![
        (
            "Display Name",
            config
                .display_name
                .clone()
                .unwrap_or_else(|| "".to_string()),
        ),
        (
            "Base URL",
            config.base_url.clone().unwrap_or_else(|| "".to_string()),
        ),
        ("API", config.api.clone().unwrap_or_else(|| "".to_string())),
        (
            "API Key Env",
            if api_key_env_set {
                config.api_key_env.clone().unwrap_or_default()
            } else {
                "(empty = auto)".to_string()
            },
        ),
        (
            "API Key",
            if api_key_value_set {
                "********".to_string()
            } else {
                "(not set)".to_string()
            },
        ),
        (
            "Developer Role",
            if supports_dev_role_applicable {
                if supports_dev_role { "on" } else { "off" }.to_string()
            } else {
                "(n/a)".to_string()
            },
        ),
        (
            "Default Reasoning",
            config
                .reasoning
                .clone()
                .filter(|value| !value.trim().is_empty())
                .unwrap_or_else(|| "-".to_string()),
        ),
    ];

    let fields_count = fields.len();
    let mut field_items: Vec<ListItem> = Vec::new();
    for (i, (label, value)) in fields.into_iter().enumerate() {
        let selected = i == app.dsh_provider_field_index;
        let line = if selected {
            Line::from(format!("{label:>15}: {value}"))
        } else {
            field_line(label, &value, 15)
        };
        field_items.push(ListItem::new(line));
    }
    let fields_list = List::new(field_items)
        .block(block(format!("Dsh Provider: {provider_id}")))
        .highlight_style(t.selected_row_style());
    let fields_selected =
        (app.dsh_provider_field_index < fields_count).then_some(app.dsh_provider_field_index);
    render_list(frame, fields_list, chunks[0], fields_selected);

    // Models section
    let mut model_items: Vec<ListItem> = Vec::new();
    for m in config.models.iter() {
        model_items.push(ListItem::new(Line::from(Span::raw(m.id.clone()))));
    }
    if model_items.is_empty() {
        model_items.push(ListItem::new(Line::from(Span::styled(
            "No models",
            t.placeholder_style(),
        ))));
    }
    let model_selected = (app.dsh_provider_field_index >= fields_count
        && !config.models.is_empty())
    .then(|| app.dsh_provider_field_index - fields_count);
    let models_list = List::new(model_items)
        .block(block("Models"))
        .highlight_style(t.selected_row_style());
    render_list(frame, models_list, chunks[1], model_selected);

    let help = Paragraph::new(vec![
        help_line(
            "Up/Down: move  Enter/e: edit field/open model  n: add model  f: fetch models  d: del model  r: refresh  q/Esc: back",
        ),
        hint_line("API Key Env: empty = auto (<PROVIDER_ID>_API_KEY)"),
    ])
    .style(t.dim_style())
    .block(help_block())
    .wrap(Wrap { trim: true });
    frame.render_widget(help, chunks[2]);
}

fn draw_dsh_model(frame: &mut Frame, app: &app::App, area: Rect) {
    let t = theme();
    let Some(provider_id) = app.dsh_provider_id.as_deref() else {
        let p = Paragraph::new(vec![Line::from(Span::styled(
            "No provider selected",
            t.warning_style(),
        ))])
        .block(block("Dsh Model"))
        .wrap(Wrap { trim: true });
        frame.render_widget(p, area);
        return;
    };
    let Some(provider) = app.dsh_current_provider() else {
        let p = Paragraph::new(vec![Line::from(Span::styled(
            "Provider not found",
            t.error_style(),
        ))])
        .block(block("Dsh Model"))
        .wrap(Wrap { trim: true });
        frame.render_widget(p, area);
        return;
    };
    let Some(model) = provider.models.get(app.dsh_model_index) else {
        let p = Paragraph::new(vec![Line::from(Span::styled(
            "Model not found",
            t.error_style(),
        ))])
        .block(block("Dsh Model"))
        .wrap(Wrap { trim: true });
        frame.render_widget(p, area);
        return;
    };

    let reasoning = model
        .reasoning_efforts
        .as_ref()
        .map(|efforts| {
            let parts: Vec<String> = efforts
                .iter()
                .map(|(level, value)| match value {
                    Some(v) => format!("{level}:{v}"),
                    None => level.clone(),
                })
                .collect();
            parts.join(", ")
        })
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "(auto from registry)".to_string());

    let fields: Vec<(&str, String)> = vec![
        ("ID", model.id.clone()),
        ("Name", model.name.clone().unwrap_or_else(|| "".to_string())),
        (
            "Context Window",
            model
                .context_window
                .map(|v| v.to_string())
                .unwrap_or_else(|| "".to_string()),
        ),
        (
            "Max Tokens",
            model
                .max_tokens
                .map(|v| v.to_string())
                .unwrap_or_else(|| "".to_string()),
        ),
        ("Reasoning", reasoning),
        (
            "Input",
            model
                .input
                .as_ref()
                .filter(|values| !values.is_empty())
                .map(|values| values.join(", "))
                .unwrap_or_else(|| "(auto from registry)".to_string()),
        ),
    ];

    let mut items: Vec<ListItem> = Vec::new();
    for (i, (label, value)) in fields.into_iter().enumerate() {
        let selected = i == app.dsh_model_field_index;
        let line = if selected {
            Line::from(format!("{label:>15}: {value}"))
        } else {
            field_line(label, &value, 15)
        };
        items.push(ListItem::new(line));
    }

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(3)].as_ref())
        .split(area);

    // Current `agent-default-model` from the composed config snapshot, if the
    // snapshot belongs to the profile this screen manages.
    let default_selection = app
        .dsh_config_snapshot
        .as_ref()
        .filter(|snapshot| {
            app.dsh_active_profile
                .as_deref()
                .is_none_or(|active| snapshot.profile.as_deref() == Some(active))
        })
        .and_then(|snapshot| {
            snapshot
                .entries
                .iter()
                .find(|entry| entry.id == "agent-default-model")
        })
        .and_then(|entry| entry.config.as_ref())
        .and_then(|config| {
            let provider = config.get("provider").and_then(serde_json::Value::as_str)?;
            let model = config.get("model").and_then(serde_json::Value::as_str)?;
            Some((provider.to_string(), model.to_string()))
        });
    let is_current_default = default_selection
        .as_ref()
        .is_some_and(|(provider, model_id)| provider == provider_id && model_id == &model.id);
    let title = if is_current_default {
        format!("Dsh Model: {} (current default)", model.id)
    } else if let Some((provider, model_id)) = default_selection.as_ref() {
        format!("Dsh Model: {} (default: {provider}/{model_id})", model.id)
    } else {
        format!("Dsh Model: {}", model.id)
    };

    let list = List::new(items)
        .block(block(title))
        .highlight_style(t.selected_row_style());
    render_list(frame, list, chunks[0], Some(app.dsh_model_field_index));

    let help = Paragraph::new(vec![
        help_line("Up/Down: select  Enter/e: edit  g: set default model  q/Esc: back"),
        hint_line("Input field: text / text+image  (auto = registry default)"),
    ])
    .style(t.dim_style())
    .block(help_block())
    .wrap(Wrap { trim: true });
    frame.render_widget(help, chunks[1]);
}

fn draw_dsh_config(frame: &mut Frame, app: &app::App, area: Rect) {
    let t = theme();
    let Some(snapshot) = app.dsh_config_snapshot.as_ref() else {
        let body = if app.dsh_config_loading {
            "Loading DSH configuration..."
        } else {
            "No DSH configuration loaded. Press r to reload."
        };
        let p = Paragraph::new(body)
            .block(block("Dsh Config"))
            .wrap(Wrap { trim: true });
        frame.render_widget(p, area);
        return;
    };

    let warnings_height = if snapshot.warnings.is_empty() {
        3
    } else {
        ((snapshot.warnings.len() * 2 + 2).min(11)) as u16
    };
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(6),
            Constraint::Length(warnings_height),
            Constraint::Min(0),
            Constraint::Length(3),
        ])
        .split(area);

    // --- Header: profile, versions and the writable patch file ---
    let profile = snapshot.profile.as_deref().unwrap_or("(none)");
    let installed = snapshot
        .installed_version
        .as_deref()
        .unwrap_or("(not detected)");
    let profile_patch = if snapshot.profile_patch_path.is_empty() {
        "(none)".to_string()
    } else {
        snapshot.profile_patch_path.clone()
    };
    let header_lines = vec![
        Line::from(vec![
            Span::styled("Profile: ", t.dim_style()),
            Span::raw(profile.to_string()),
            Span::raw("    "),
            Span::styled("Schema: ", t.dim_style()),
            Span::raw(snapshot.schema_version.clone()),
            Span::raw("    "),
            Span::styled("Installed: ", t.dim_style()),
            Span::raw(installed.to_string()),
        ]),
        Line::from(vec![
            Span::styled("Profile patch: ", t.dim_style()),
            Span::raw(profile_patch),
        ]),
        Line::from(vec![
            Span::styled("Home patch: ", t.dim_style()),
            Span::raw(snapshot.home_patch_path.clone()),
            Span::styled(
                format!(" ({})", present_label(snapshot.home_patch_exists)),
                t.dim_style(),
            ),
        ]),
        Line::from(vec![
            Span::styled("Legacy settings: ", t.dim_style()),
            Span::raw(snapshot.legacy_settings_path.clone()),
            Span::styled(
                format!(" ({})", present_label(snapshot.legacy_settings_exists)),
                t.dim_style(),
            ),
            Span::raw("    "),
            Span::styled("Patch hash: ", t.dim_style()),
            Span::raw(snapshot.patch_hash.clone()),
        ]),
    ];
    frame.render_widget(
        Paragraph::new(header_lines).block(block("Dsh Config")),
        chunks[0],
    );

    // --- Warnings: [E]/[W]/[i] + message + hint ---
    let mut warning_lines: Vec<Line> = Vec::new();
    if snapshot.warnings.is_empty() {
        warning_lines.push(Line::from(Span::styled(
            "No warnings",
            t.placeholder_style(),
        )));
    } else {
        for warning in &snapshot.warnings {
            let (prefix, style) = match warning.severity.as_str() {
                "error" => ("[E]", t.error_style()),
                "warning" => ("[W]", t.warning_fg_style()),
                _ => ("[i]", t.dim_style()),
            };
            let mut spans = vec![
                Span::styled(prefix.to_string(), style),
                Span::raw(" "),
                Span::raw(warning.message.clone()),
            ];
            if let Some(entry_id) = warning.entry_id.as_ref() {
                spans.push(Span::styled(format!(" ({entry_id})"), t.dim_style()));
            }
            warning_lines.push(Line::from(spans));
            warning_lines.push(Line::from(vec![
                Span::raw("    "),
                Span::styled(warning.hint.clone(), t.dim_style()),
            ]));
        }
    }
    frame.render_widget(
        Paragraph::new(warning_lines)
            .block(block(format!("Warnings ({})", snapshot.warnings.len()))),
        chunks[1],
    );

    // --- Entries, grouped by schema tier, plus expanded fields ---
    let ordered = app.dsh_config_ordered_entries();
    let mut items: Vec<ListItem> = Vec::new();
    let mut selected_row: Option<usize> = None;
    let mut current_tier: Option<&str> = None;
    for (entry_index, entry) in ordered.iter().enumerate() {
        if current_tier != Some(entry.tier.as_str()) {
            current_tier = Some(entry.tier.as_str());
            items.push(ListItem::new(Line::from(Span::styled(
                format!("-- tier {} --", entry.tier),
                t.dim_style(),
            ))));
        }
        let expanded = app.dsh_config_expanded.contains(&entry.id);
        let marker = if expanded { "v" } else { ">" };
        let mut spans = vec![
            Span::raw(format!("{marker} ")),
            Span::raw(entry.id.clone()),
            Span::styled(format!("  [{}]", entry.layer), t.dim_style()),
        ];
        if entry.disabled {
            spans.push(Span::styled(" [disabled]", t.warning_fg_style()));
        }
        if entry.overridden {
            spans.push(Span::styled(" [override]", t.success_fg_style()));
        }
        if entry.shadowed_by_home {
            spans.push(Span::styled(" [home]", t.warning_fg_style()));
        }
        if entry.has_js {
            spans.push(Span::styled(" [js]", t.dim_style()));
        }
        if !entry.fields.is_empty() {
            spans.push(Span::styled(
                format!("  {} fields", entry.fields.len()),
                t.dim_style(),
            ));
        }
        if app.dsh_config_focus == app::DshConfigFocus::Entries
            && entry_index == app.dsh_config_index
        {
            selected_row = Some(items.len());
        }
        items.push(ListItem::new(Line::from(spans)));

        if expanded {
            if entry.fields.is_empty() {
                items.push(ListItem::new(Line::from(vec![
                    Span::raw("    "),
                    Span::styled("(no config fields)", t.placeholder_style()),
                ])));
            }
            for (field_index, field) in entry.fields.iter().enumerate() {
                if app.dsh_config_focus == app::DshConfigFocus::Fields
                    && entry_index == app.dsh_config_index
                    && field_index == app.dsh_config_field_index
                {
                    selected_row = Some(items.len());
                }
                items.push(ListItem::new(dsh_config_field_line(field)));
            }
        }
    }
    if items.is_empty() {
        items.push(ListItem::new(Line::from(Span::styled(
            "No configuration entries",
            t.placeholder_style(),
        ))));
    }
    let entries_title = if app.dsh_config_loading {
        format!("Entries ({}) - refreshing...", ordered.len())
    } else {
        format!("Entries ({})", ordered.len())
    };
    let list = List::new(items)
        .block(block_focus(
            entries_title.as_str(),
            app.dsh_config_focus == app::DshConfigFocus::Entries,
        ))
        .highlight_style(t.selected_row_style());
    render_list(frame, list, chunks[2], selected_row);

    let help_text = if app.dsh_config_focus == app::DshConfigFocus::Fields {
        "Enter: edit field  Tab: entries  Esc: back"
    } else {
        "Enter: expand  Tab: fields  d: toggle  r: reload  Esc: back"
    };
    frame.render_widget(help_paragraph(help_text), chunks[3]);
}

fn present_label(present: bool) -> &'static str {
    if present {
        "present"
    } else {
        "absent"
    }
}

fn dsh_config_json_text(value: &serde_json::Value) -> String {
    match value {
        serde_json::Value::String(text) => text.clone(),
        serde_json::Value::Object(object) if object.len() == 2 => {
            if let (Some(provider), Some(model)) = (
                object.get("provider").and_then(serde_json::Value::as_str),
                object.get("model").and_then(serde_json::Value::as_str),
            ) {
                return format!("{provider}/{model}");
            }
            value.to_string()
        }
        other => other.to_string(),
    }
}

fn truncate_chars(value: &str, max_chars: usize) -> String {
    if value.chars().count() <= max_chars {
        return value.to_string();
    }
    let mut truncated: String = value.chars().take(max_chars.saturating_sub(1)).collect();
    truncated.push('~');
    truncated
}

fn dsh_config_field_line(field: &droidgear_core::dsh_config::DshConfigFieldView) -> Line<'static> {
    let t = theme();
    let value = if field.secret {
        "<secret>".to_string()
    } else {
        field
            .value
            .as_ref()
            .map(dsh_config_json_text)
            .map(|text| truncate_chars(&text, 48))
            .unwrap_or_else(|| "(not set)".to_string())
    };
    let mut spans = vec![
        Span::raw("    "),
        Span::styled(
            format!("{:<22}", truncate_chars(&field.name, 22)),
            Style::default().add_modifier(Modifier::BOLD),
        ),
        Span::styled(format!("{:<8}", field.kind), t.dim_style()),
        Span::raw(value),
    ];
    if field.volatile {
        spans.push(Span::styled(" [volatile]", t.dim_style()));
    }
    if field.secret {
        spans.push(Span::styled(" [secret]", t.warning_fg_style()));
    }
    if field.overridden {
        spans.push(Span::styled(" [override]", t.success_fg_style()));
    }
    if let Some(default) = field.default.as_ref() {
        let default_text = truncate_chars(&dsh_config_json_text(default), 32);
        spans.push(Span::styled(
            format!(" default: {default_text}"),
            t.dim_style(),
        ));
    }
    Line::from(spans)
}

fn draw_omp_profiles(frame: &mut Frame, app: &app::App, area: Rect) {
    let active = app.omp_active_id.as_deref();
    let selected_index = app.omp_index;
    draw_profile_list(
        frame,
        area,
        "OMP Profiles",
        app.omp_profiles
            .iter()
            .map(|p| (p.name.as_str(), p.id.as_str())),
        active,
        selected_index,
        "Up/Down: select  Enter/e: open  a: apply  n: new  c: copy  d: delete  p: custom providers  r: refresh  q/Esc: back",
    );
}

fn draw_omp_profile(frame: &mut Frame, app: &app::App, area: Rect) {
    let t = theme();
    let Some(profile) = app.omp_detail.as_ref() else {
        let p = Paragraph::new(vec![Line::from(Span::styled(
            "Failed to load profile",
            t.error_style(),
        ))])
        .block(block("OMP Profile"))
        .wrap(Wrap { trim: true });
        frame.render_widget(p, area);
        return;
    };

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(2)].as_ref())
        .split(area);

    // Fields: 0=Name, 1=Description, 2..=16 every OMP role, 17=default thinking
    // level, 18=model presets.
    let mut fields: Vec<(&str, String)> = vec![
        ("Name", profile.name.clone()),
        (
            "Description",
            profile
                .description
                .clone()
                .unwrap_or_else(|| "".to_string()),
        ),
    ];
    for role in droidgear_core::omp_roles::OMP_ROLE_NAMES {
        fields.push((
            role,
            droidgear_core::omp_roles::role_value(&profile.model_roles, role).unwrap_or_default(),
        ));
    }
    fields.push((
        "Thinking",
        profile.default_thinking_level.clone().unwrap_or_default(),
    ));
    fields.push((
        "Presets",
        match profile.model_presets.as_ref() {
            Some(presets) => format!("{} preset(s)", presets.len()),
            None => "(not set)".to_string(),
        },
    ));

    let mut field_items: Vec<ListItem> = Vec::new();
    for (i, (label, value)) in fields.into_iter().enumerate() {
        let selected = i == app.omp_detail_field_index;
        let line = if selected {
            Line::from(format!("{label:>14}: {value}"))
        } else {
            field_line(label, &value, 14)
        };
        field_items.push(ListItem::new(line));
    }
    let field_list = List::new(field_items)
        .block(block(format!("OMP Profile: {}", profile.name)))
        .highlight_style(t.selected_row_style());
    render_list(
        frame,
        field_list,
        chunks[0],
        Some(app.omp_detail_field_index),
    );

    let help =
        help_paragraph("Up/Down: move  Enter/e: edit field  a: apply  l: load live  q/Esc: back");
    frame.render_widget(help, chunks[1]);
}

fn draw_omp_providers(frame: &mut Frame, app: &app::App, area: Rect) {
    let selected = app.omp_provider_index;
    draw_profile_list(
        frame,
        area,
        "OMP Custom Providers",
        app.omp_custom_providers
            .iter()
            .map(|p| (p.provider_id.as_str(), p.provider_id.as_str())),
        None,
        selected,
        "Up/Down: select  Enter/e: edit  n: new  d: delete  r: refresh  q/Esc: back",
    );
}

fn draw_omp_provider(frame: &mut Frame, app: &app::App, area: Rect) {
    let t = theme();
    let Some(id) = app.omp_provider_id.as_deref() else {
        return;
    };
    let Some(entry) = app
        .omp_custom_providers
        .iter()
        .find(|p| p.provider_id == id)
    else {
        return;
    };
    let c = &entry.config;
    let fields = vec![
        ("Base URL", c.base_url.clone().unwrap_or_default()),
        ("API", c.api.clone().unwrap_or_default()),
        (
            "API key",
            c.api_key
                .as_ref()
                .map(|_| "(set)".to_string())
                .unwrap_or_default(),
        ),
        ("Transport", c.transport.clone().unwrap_or_default()),
        (
            "Models",
            c.models
                .iter()
                .map(|m| m.id.as_str())
                .collect::<Vec<_>>()
                .join(", "),
        ),
    ];
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(2)].as_ref())
        .split(area);
    let items: Vec<ListItem> = fields
        .into_iter()
        .enumerate()
        .map(|(i, (label, value))| {
            let line = if i == app.omp_provider_field_index {
                Line::from(format!("{label:>14}: {value}"))
            } else {
                field_line(label, &value, 14)
            };
            ListItem::new(line)
        })
        .collect();
    let list = List::new(items)
        .block(block(format!("OMP Provider: {id}")))
        .highlight_style(t.selected_row_style());
    render_list(frame, list, chunks[0], Some(app.omp_provider_field_index));
    frame.render_widget(
        help_paragraph(
            "Up/Down: move  Enter/e: edit  m: models JSON  i: import channel  r: refresh  q/Esc: back",
        ),
        chunks[1],
    );
}

fn draw_hermes_profiles(frame: &mut Frame, app: &app::App, area: Rect) {
    let active = app.hermes_active_id.as_deref();
    let selected_index = app.hermes_index;
    draw_profile_list(
        frame,
        area,
        "Hermes Profiles",
        app.hermes_profiles
            .iter()
            .map(|p| (p.name.as_str(), p.id.as_str())),
        active,
        selected_index,
        "Up/Down: select  Enter/e: open  a: apply  n: new  c: copy  d: delete  r: refresh  q/Esc: back",
    );
}

fn draw_hermes_profile(frame: &mut Frame, app: &app::App, area: Rect) {
    let t = theme();
    let Some(profile) = app.hermes_detail.as_ref() else {
        let p = Paragraph::new(vec![Line::from(Span::styled(
            "Failed to load profile",
            t.error_style(),
        ))])
        .block(block("Hermes Profile"))
        .wrap(Wrap { trim: true });
        frame.render_widget(p, area);
        return;
    };

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(2)].as_ref())
        .split(area);

    let mut items: Vec<ListItem> = Vec::new();

    let fields: Vec<(&str, String)> = vec![
        ("Name", profile.name.clone()),
        (
            "Description",
            profile
                .description
                .clone()
                .unwrap_or_else(|| "".to_string()),
        ),
        (
            "Reasoning Effort",
            profile
                .reasoning_effort
                .clone()
                .unwrap_or_else(|| "(none)".to_string()),
        ),
    ];
    for (i, (label, value)) in fields.into_iter().enumerate() {
        let selected = i == app.hermes_detail_field_index;
        let line = if selected {
            Line::from(format!("{label:>16}: {value}"))
        } else {
            field_line_custom(label, &value, 16, None)
        };
        items.push(ListItem::new(line));
    }

    // Model config entries (one row per entry)
    for (i, entry) in profile.models.iter().enumerate() {
        let field_idx = 3 + i;
        let selected = field_idx == app.hermes_detail_field_index;
        let marker = if entry.is_default { '*' } else { ' ' };
        let display = format!(
            "[{marker}] {} | {} | {} | {}",
            entry.name.clone().unwrap_or_else(|| "—".to_string()),
            entry.default.clone().unwrap_or_else(|| "—".to_string()),
            entry.provider.clone().unwrap_or_else(|| "—".to_string()),
            entry.base_url.clone().unwrap_or_else(|| "—".to_string()),
        );
        let line = if selected {
            Line::from(format!("        Model #{}: {display}", i + 1))
        } else {
            Line::from(Span::styled(
                format!("        Model #{}: {display}", i + 1),
                t.dim_style(),
            ))
        };
        items.push(ListItem::new(line));
    }

    let list = List::new(items)
        .block(block(format!("Hermes Profile: {}", profile.name)))
        .highlight_style(t.selected_row_style());
    render_list(frame, list, chunks[0], Some(app.hermes_detail_field_index));

    let help = help_paragraph(
        "Up/Down: move  Enter/e: edit  n: add model  s: set default  d: delete model  a: apply  l: load live  q/Esc: back",
    );
    frame.render_widget(help, chunks[1]);
}

fn draw_hermes_provider(frame: &mut Frame, app: &app::App, area: Rect) {
    let t = theme();
    let Some(profile) = app.hermes_detail.as_ref() else {
        let p = Paragraph::new(vec![Line::from(Span::styled(
            "Failed to load profile",
            t.error_style(),
        ))])
        .block(block("Hermes Model Config"))
        .wrap(Wrap { trim: true });
        frame.render_widget(p, area);
        return;
    };

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(2)].as_ref())
        .split(area);

    let Some(entry) = profile.models.get(app.hermes_model_index) else {
        let p = Paragraph::new("No model config. Press n on the profile screen to add one.")
            .block(block(format!("Hermes Model Config: {}", profile.name)))
            .wrap(Wrap { trim: true });
        frame.render_widget(p, area);
        return;
    };

    let api_key_set = entry
        .api_key
        .as_deref()
        .is_some_and(|k| !k.trim().is_empty());

    let fields: Vec<(&str, String)> = vec![
        ("Name", entry.name.clone().unwrap_or_else(|| "".to_string())),
        (
            "Default Model",
            entry.default.clone().unwrap_or_else(|| "".to_string()),
        ),
        (
            "Provider",
            entry.provider.clone().unwrap_or_else(|| "".to_string()),
        ),
        (
            "Base URL",
            entry.base_url.clone().unwrap_or_else(|| "".to_string()),
        ),
        (
            "API Key",
            if api_key_set {
                "********".to_string()
            } else {
                "(not set)".to_string()
            },
        ),
    ];

    let mut items: Vec<ListItem> = Vec::new();
    for (i, (label, value)) in fields.into_iter().enumerate() {
        let selected = i == app.hermes_provider_field_index;
        let line = if selected {
            Line::from(format!("{label:>16}: {value}"))
        } else {
            let custom_style = match label {
                "API Key" if value == "********" => Some(t.success_fg_style()),
                _ => None,
            };
            field_line_custom(label, &value, 16, custom_style)
        };
        items.push(ListItem::new(line));
    }

    let total = profile.models.len();
    let title = format!(
        "Hermes Model Config: {} [#{}/{}]{}",
        profile.name,
        app.hermes_model_index + 1,
        total,
        if entry.is_default { " (default)" } else { "" }
    );
    let list = List::new(items)
        .block(block(title))
        .highlight_style(t.selected_row_style());
    render_list(
        frame,
        list,
        chunks[0],
        Some(app.hermes_provider_field_index),
    );

    let help = help_paragraph(
        "Up/Down: select  Enter/e: edit  s: set as default  d: delete  i: import from channel  q/Esc: back",
    );
    frame.render_widget(help, chunks[1]);
}

fn draw_factory_auth(frame: &mut Frame, app: &app::App, area: Rect) {
    let t = theme();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(2)].as_ref())
        .split(area);

    let mut lines: Vec<Line> = Vec::new();
    for (i, profile) in app.factory_auth_profiles.iter().enumerate() {
        let selected = i == app.factory_auth_index;
        let style = if selected {
            t.selected_style()
        } else {
            Style::default()
        };
        let active_tag = if app.factory_auth_active.as_deref() == Some(&profile.name) {
            " [active]"
        } else {
            ""
        };
        lines.push(Line::from(vec![
            Span::styled(format!("{}{}", profile.label, active_tag), style),
            Span::styled(
                format!("  ({})", profile.name),
                if selected {
                    t.selected_style()
                } else {
                    t.dim_style()
                },
            ),
        ]));
    }

    if lines.is_empty() {
        lines.push(Line::from(Span::styled(
            "No auth profiles saved",
            t.dim_style(),
        )));
    }

    let list = Paragraph::new(lines).block(
        Block::default()
            .borders(Borders::ALL)
            .title(crumb_title(app, " Factory Auth Profiles ")),
    );
    frame.render_widget(list, chunks[0]);

    let help = help_paragraph(
        "Up/Down: select  Enter: switch  s: save current  r: rename  d: delete  q/Esc: back",
    );
    frame.render_widget(help, chunks[1]);
}

fn draw_codex_auth(frame: &mut Frame, app: &app::App, area: Rect) {
    let t = theme();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(2)].as_ref())
        .split(area);

    let mut lines: Vec<Line> = Vec::new();
    for (i, profile) in app.codex_auth_profiles.iter().enumerate() {
        let selected = i == app.codex_auth_index;
        let style = if selected {
            t.selected_style()
        } else {
            Style::default()
        };
        let active_tag = if app.codex_auth_active.as_deref() == Some(&profile.name) {
            " [active]"
        } else {
            ""
        };
        let official_tag = if profile.is_official {
            " [official]"
        } else {
            ""
        };
        lines.push(Line::from(vec![
            Span::styled(
                format!("{}{}{}", profile.label, official_tag, active_tag),
                style,
            ),
            Span::styled(
                format!("  ({})", profile.name),
                if selected {
                    t.selected_style()
                } else {
                    t.dim_style()
                },
            ),
        ]));
    }

    if lines.is_empty() {
        lines.push(Line::from(Span::styled(
            "No auth profiles saved",
            t.dim_style(),
        )));
    }

    let crumb = crumb_title(app, "Codex Auth Profiles");
    let title = if app.codex_auth_is_current_official {
        format!(" {crumb} (current: official) ")
    } else {
        format!(" {crumb} (current: BYOK) ")
    };
    let list = Paragraph::new(lines).block(Block::default().borders(Borders::ALL).title(title));
    frame.render_widget(list, chunks[0]);

    let help = help_paragraph(
        "Up/Down: select  Enter: switch  s: save current  w: overwrite  r: rename  d: delete  q/Esc: back",
    );
    frame.render_widget(help, chunks[1]);
}

/// Format epoch milliseconds as "YYYY-MM-DD HH:MM" (UTC) without extra crates.
pub(crate) fn format_epoch_minutes(millis: f64) -> String {
    if !millis.is_finite() || millis <= 0.0 {
        return "-".to_string();
    }
    let total = (millis / 1000.0) as i64;
    let days = total.div_euclid(86_400);
    let minutes = total.rem_euclid(86_400) / 60;
    let (year, month, day) = civil_from_days(days);
    format!(
        "{year:04}-{month:02}-{day:02} {:02}:{:02}",
        minutes / 60,
        minutes % 60
    )
}

/// Days since 1970-01-01 to a civil (year, month, day) date.
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let day_of_era = shifted.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let mut year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_prime = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_prime + 2) / 5 + 1;
    let month = if month_prime < 10 {
        month_prime + 3
    } else {
        month_prime - 9
    };
    if month <= 2 {
        year += 1;
    }
    (year, month as u32, day as u32)
}

fn draw_minimax_providers(frame: &mut Frame, app: &app::App, area: Rect) {
    let t = theme();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(2)].as_ref())
        .split(area);

    let mut items: Vec<ListItem> = Vec::new();
    for (i, provider_id) in app.minimax_provider_ids.iter().enumerate() {
        let selected = i == app.minimax_provider_index;
        let provider = app
            .minimax_config
            .as_ref()
            .and_then(|config| config.providers.get(provider_id));
        let name = provider
            .and_then(|provider| provider.name.clone())
            .unwrap_or_else(|| provider_id.clone());
        let api = provider
            .and_then(|provider| provider.api.clone())
            .unwrap_or_default();
        let model_count = provider.map(|provider| provider.models.len()).unwrap_or(0);
        let enabled = provider
            .and_then(|provider| provider.enabled)
            .unwrap_or(true);

        let mut spans = vec![
            Span::raw(name),
            Span::raw("  "),
            if selected {
                Span::raw(format!("[{provider_id}]"))
            } else {
                Span::styled(format!("[{provider_id}]"), t.dim_style())
            },
            Span::raw("  "),
            Span::styled(api, t.key_style()),
            Span::raw("  "),
            if selected {
                Span::raw(format!("{model_count} model(s)"))
            } else {
                Span::styled(format!("{model_count} model(s)"), t.dim_style())
            },
        ];
        if !enabled {
            spans.push(Span::raw("  "));
            spans.push(Span::styled("disabled", t.warning_fg_style()));
        }
        items.push(ListItem::new(Line::from(spans)));
    }
    if items.is_empty() {
        items.push(ListItem::new(Line::from(Span::styled(
            "No MiniMax providers",
            t.placeholder_style(),
        ))));
    }

    let selected = (!app.minimax_provider_ids.is_empty()).then_some(app.minimax_provider_index);
    let list = List::new(items)
        .block(block(crumb_title(app, "MiniMax Providers")))
        .highlight_style(t.selected_row_style());
    render_list(frame, list, chunks[0], selected);

    let help = help_paragraph(
        "Up/Down: select  Enter/e: open  n: new  c: copy  d: delete  i: import  t: test  r: refresh  q/Esc: back",
    );
    frame.render_widget(help, chunks[1]);
}

fn draw_minimax_provider(frame: &mut Frame, app: &app::App, area: Rect) {
    let t = theme();
    let Some(draft) = app.minimax_provider_draft.as_ref() else {
        let p = Paragraph::new(vec![Line::from(Span::styled(
            "Failed to load provider",
            t.error_style(),
        ))])
        .block(block("MiniMax Provider"))
        .wrap(Wrap { trim: true });
        frame.render_widget(p, area);
        return;
    };

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(2)].as_ref())
        .split(area);

    let options = draft.options.clone().unwrap_or_default();
    let mut fields: Vec<(String, String)> = vec![
        ("Name".to_string(), draft.name.clone().unwrap_or_default()),
        ("Kind".to_string(), draft.kind.clone().unwrap_or_default()),
        (
            "Enabled".to_string(),
            if draft.enabled == Some(false) {
                "false".to_string()
            } else {
                "true".to_string()
            },
        ),
        ("API".to_string(), draft.api.clone().unwrap_or_default()),
        (
            "Base URL".to_string(),
            options.base_url.clone().unwrap_or_default(),
        ),
        (
            "API key".to_string(),
            if options.api_key.is_some() {
                "(set)".to_string()
            } else {
                "(not set)".to_string()
            },
        ),
    ];
    for (model_id, model) in &draft.models {
        let mut detail = Vec::new();
        if let Some(name) = model.name.as_ref().filter(|name| !name.trim().is_empty()) {
            detail.push(name.clone());
        }
        if model.enabled == Some(false) {
            detail.push("disabled".to_string());
        }
        if let Some(context) = model.limit.as_ref().and_then(|limit| limit.context) {
            detail.push(format!("ctx {context}"));
        }
        fields.push((model_id.clone(), detail.join("  ")));
    }

    let mut field_items: Vec<ListItem> = Vec::new();
    for (i, (label, value)) in fields.iter().enumerate() {
        let selected = i == app.minimax_provider_field_index;
        let line = if selected {
            Line::from(format!("{label:>14}: {value}"))
        } else {
            field_line(label, value, 14)
        };
        field_items.push(ListItem::new(line));
    }
    let provider_id = app.minimax_provider_id.clone().unwrap_or_default();
    let field_list = List::new(field_items)
        .block(block(format!("MiniMax Provider: {provider_id}")))
        .highlight_style(t.selected_row_style());
    render_list(
        frame,
        field_list,
        chunks[0],
        Some(app.minimax_provider_field_index),
    );

    let help = help_paragraph(
        "Up/Down: move  Enter/e: edit field  a: add model  s: save  t: test  m: set default model  i: import  d: delete model  r: reload  q/Esc: back",
    );
    frame.render_widget(help, chunks[1]);
}

fn draw_minimax_model(frame: &mut Frame, app: &app::App, area: Rect) {
    let t = theme();
    let Some(model_id) = app.minimax_model_id.clone() else {
        return;
    };
    let Some(model) = app
        .minimax_provider_draft
        .as_ref()
        .and_then(|provider| provider.models.get(&model_id))
    else {
        return;
    };

    let fields = vec![
        ("Model id".to_string(), model_id.clone()),
        ("Name".to_string(), model.name.clone().unwrap_or_default()),
        (
            "Enabled".to_string(),
            if model.enabled == Some(false) {
                "false".to_string()
            } else {
                "true".to_string()
            },
        ),
        (
            "Context".to_string(),
            model
                .limit
                .as_ref()
                .and_then(|limit| limit.context)
                .map(|value| value.to_string())
                .unwrap_or_default(),
        ),
        (
            "Output".to_string(),
            model
                .limit
                .as_ref()
                .and_then(|limit| limit.output)
                .map(|value| value.to_string())
                .unwrap_or_default(),
        ),
        (
            "Reasoning".to_string(),
            if model.reasoning == Some(true) {
                "true".to_string()
            } else {
                "false".to_string()
            },
        ),
        (
            "Tool call".to_string(),
            if model.tool_call == Some(true) {
                "true".to_string()
            } else {
                "false".to_string()
            },
        ),
        (
            "Modalities".to_string(),
            model
                .modalities
                .as_ref()
                .map(|modalities| {
                    let mut parts = Vec::new();
                    if !modalities.input.is_empty() {
                        parts.push(format!("in: {}", modalities.input.join("/")));
                    }
                    if !modalities.output.is_empty() {
                        parts.push(format!("out: {}", modalities.output.join("/")));
                    }
                    parts.join("  ")
                })
                .unwrap_or_default(),
        ),
        (
            "Thinking".to_string(),
            model
                .thinking
                .as_ref()
                .map(|thinking| thinking.effort_options.join(", "))
                .unwrap_or_default(),
        ),
    ];

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(2)].as_ref())
        .split(area);
    let items: Vec<ListItem> = fields
        .iter()
        .enumerate()
        .map(|(i, (label, value))| {
            let line = if i == app.minimax_model_field_index {
                Line::from(format!("{label:>14}: {value}"))
            } else {
                field_line(label, value, 14)
            };
            ListItem::new(line)
        })
        .collect();
    let list = List::new(items)
        .block(block(format!("MiniMax Model: {model_id}")))
        .highlight_style(t.selected_row_style());
    render_list(frame, list, chunks[0], Some(app.minimax_model_field_index));
    frame.render_widget(
        help_paragraph(
            "Up/Down: move  Enter/e: edit field  s: save  t: test  m: set default model  d: delete model  r: reload  q/Esc: back",
        ),
        chunks[1],
    );
}

fn draw_minimax_runtime(frame: &mut Frame, app: &app::App, area: Rect) {
    let t = theme();
    let runtime = app
        .minimax_config
        .as_ref()
        .map(|config| config.runtime.clone())
        .unwrap_or_default();

    let fields = [
        (
            "defaultModel".to_string(),
            runtime.default_model.clone().unwrap_or_default(),
        ),
        (
            "defaultModelVariant".to_string(),
            runtime.default_model_variant.clone().unwrap_or_default(),
        ),
        (
            "permissionMode".to_string(),
            runtime.permission_mode.clone().unwrap_or_default(),
        ),
        (
            "minimaxModelSource".to_string(),
            runtime.minimax_model_source.clone().unwrap_or_default(),
        ),
    ];

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(2)].as_ref())
        .split(area);
    let items: Vec<ListItem> = fields
        .iter()
        .enumerate()
        .map(|(i, (label, value))| {
            let line = if i == app.minimax_runtime_field_index {
                Line::from(format!("{label:>20}: {value}"))
            } else {
                field_line(label, value, 20)
            };
            ListItem::new(line)
        })
        .collect();
    let list = List::new(items)
        .block(block(crumb_title(app, "MiniMax Runtime")))
        .highlight_style(t.selected_row_style());
    render_list(
        frame,
        list,
        chunks[0],
        Some(app.minimax_runtime_field_index),
    );
    frame.render_widget(
        help_paragraph("Up/Down: move  Enter/e: edit  r: refresh  q/Esc: back"),
        chunks[1],
    );
}

fn draw_minimax_sessions(frame: &mut Frame, app: &app::App, area: Rect) {
    let t = theme();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(2)].as_ref())
        .split(area);

    let mut items: Vec<ListItem> = Vec::new();
    for (i, session) in app.minimax_sessions.iter().enumerate() {
        let selected = i == app.minimax_sessions_index;
        let mut spans = vec![
            Span::raw(session.title.clone()),
            Span::raw("  "),
            if selected {
                Span::raw(format!("[{}]", format_epoch_minutes(session.modified_at)))
            } else {
                Span::styled(
                    format!("[{}]", format_epoch_minutes(session.modified_at)),
                    t.dim_style(),
                )
            },
            Span::raw("  "),
            Span::styled(session.model.clone(), t.key_style()),
        ];
        append_session_token_spans(&mut spans, &session.token_usage, selected, t);
        items.push(ListItem::new(Line::from(spans)));
    }
    if items.is_empty() {
        items.push(ListItem::new(Line::from(Span::styled(
            "No MiniMax sessions",
            t.placeholder_style(),
        ))));
    }

    let selected = (!app.minimax_sessions.is_empty()).then_some(app.minimax_sessions_index);
    let list = List::new(items)
        .block(block(crumb_title(app, "MiniMax Sessions")))
        .highlight_style(t.selected_row_style());
    render_list(frame, list, chunks[0], selected);

    let help = help_paragraph(
        "Up/Down: select  Enter/v: view  e: export  E: batch export  r: refresh  q/Esc: back",
    );
    frame.render_widget(help, chunks[1]);
}

fn draw_minimax_cli(frame: &mut Frame, app: &app::App, area: Rect) {
    let t = theme();
    let status = app.minimax_cli_status.clone().unwrap_or_default();

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(2)].as_ref())
        .split(area);

    let mut items: Vec<ListItem> = Vec::new();
    items.push(ListItem::new(Line::from(vec![
        Span::raw("Launch mcode"),
        Span::raw("  "),
        Span::styled("Enter: run mcode in this terminal", t.dim_style()),
    ])));
    items.push(ListItem::new(Line::from(vec![
        Span::raw("Status"),
        Span::raw("  "),
        if status.installed {
            Span::styled("installed", t.success_fg_style())
        } else {
            Span::styled("not installed", t.warning_fg_style())
        },
    ])));
    if let Some(program) = status.program.as_deref() {
        items.push(ListItem::new(Line::from(Span::styled(
            format!("  program: {program}"),
            t.dim_style(),
        ))));
    }
    if let Some(version) = status.version.as_deref() {
        items.push(ListItem::new(Line::from(Span::styled(
            format!("  version: {version}"),
            t.dim_style(),
        ))));
    }
    if let Some(error) = status.error.as_deref() {
        items.push(ListItem::new(Line::from(Span::styled(
            format!("  error: {error}"),
            t.warning_fg_style(),
        ))));
    }
    if !status.installed {
        items.push(ListItem::new(Line::from(Span::styled(
            "Install commands:",
            t.key_style(),
        ))));
        for command in droidgear_core::minimax_cli::mcode_install_commands() {
            items.push(ListItem::new(Line::from(Span::styled(
                format!("  [{}] {}", command.label, command.command),
                t.dim_style(),
            ))));
        }
    }

    let selected = Some(app.minimax_cli_index);
    let list = List::new(items)
        .block(block(crumb_title(app, "MiniMax CLI")))
        .highlight_style(t.selected_row_style());
    render_list(frame, list, chunks[0], selected);

    let help = help_paragraph("Up/Down: move  Enter: run mcode  r: re-detect  q/Esc: back");
    frame.render_widget(help, chunks[1]);
}

#[derive(Debug, Clone, Copy)]
struct AntigravityPreviewPalette {
    resolved_name: &'static str,
    bg: Color,
    fg: Color,
    muted: Color,
    accent: Color,
    accent_text: Color,
    mode: Color,
    tool: Color,
    success: Color,
    warning: Color,
    diff_add: Color,
    diff_del: Color,
    border: Color,
    divider: Color,
}

fn palette_for_scheme(scheme: &str) -> AntigravityPreviewPalette {
    match scheme.trim().to_ascii_lowercase().as_str() {
        "light" => AntigravityPreviewPalette {
            resolved_name: "light",
            bg: Color::Rgb(255, 255, 255),
            fg: Color::Rgb(24, 24, 27),
            muted: Color::Rgb(113, 113, 122),
            accent: Color::Rgb(37, 99, 235),
            accent_text: Color::Rgb(255, 255, 255),
            mode: Color::Rgb(234, 88, 12),
            tool: Color::Rgb(2, 132, 199),
            success: Color::Rgb(22, 163, 74),
            warning: Color::Rgb(217, 119, 6),
            diff_add: Color::Rgb(4, 120, 87),
            diff_del: Color::Rgb(185, 28, 28),
            border: Color::Rgb(212, 212, 216),
            divider: Color::Rgb(212, 212, 216),
        },
        "solarized light" => AntigravityPreviewPalette {
            resolved_name: "solarized light",
            bg: Color::Rgb(253, 246, 227),
            fg: Color::Rgb(88, 110, 117),
            muted: Color::Rgb(131, 148, 150),
            accent: Color::Rgb(38, 139, 210),
            accent_text: Color::Rgb(253, 246, 227),
            mode: Color::Rgb(203, 75, 22),
            tool: Color::Rgb(42, 161, 152),
            success: Color::Rgb(133, 153, 0),
            warning: Color::Rgb(181, 137, 0),
            diff_add: Color::Rgb(108, 124, 0),
            diff_del: Color::Rgb(203, 75, 22),
            border: Color::Rgb(217, 210, 190),
            divider: Color::Rgb(201, 193, 171),
        },
        "colorblind-friendly light" => AntigravityPreviewPalette {
            resolved_name: "colorblind-friendly light",
            bg: Color::Rgb(255, 255, 255),
            fg: Color::Rgb(22, 27, 34),
            muted: Color::Rgb(87, 96, 106),
            accent: Color::Rgb(0, 114, 178),
            accent_text: Color::Rgb(255, 255, 255),
            mode: Color::Rgb(213, 94, 0),
            tool: Color::Rgb(0, 114, 178),
            success: Color::Rgb(0, 158, 115),
            warning: Color::Rgb(230, 159, 0),
            diff_add: Color::Rgb(0, 90, 141),
            diff_del: Color::Rgb(179, 77, 0),
            border: Color::Rgb(216, 224, 234),
            divider: Color::Rgb(198, 209, 223),
        },
        "solarized dark" => AntigravityPreviewPalette {
            resolved_name: "solarized dark",
            bg: Color::Rgb(0, 43, 54),
            fg: Color::Rgb(147, 161, 161),
            muted: Color::Rgb(101, 123, 131),
            accent: Color::Rgb(38, 139, 210),
            accent_text: Color::Rgb(253, 246, 227),
            mode: Color::Rgb(203, 75, 22),
            tool: Color::Rgb(42, 161, 152),
            success: Color::Rgb(133, 153, 0),
            warning: Color::Rgb(181, 137, 0),
            diff_add: Color::Rgb(168, 189, 28),
            diff_del: Color::Rgb(240, 104, 101),
            border: Color::Rgb(19, 73, 87),
            divider: Color::Rgb(29, 90, 106),
        },
        "colorblind-friendly dark" => AntigravityPreviewPalette {
            resolved_name: "colorblind-friendly dark",
            bg: Color::Rgb(11, 13, 18),
            fg: Color::Rgb(238, 242, 246),
            muted: Color::Rgb(148, 163, 184),
            accent: Color::Rgb(86, 180, 233),
            accent_text: Color::Rgb(11, 16, 23),
            mode: Color::Rgb(230, 159, 0),
            tool: Color::Rgb(86, 180, 233),
            success: Color::Rgb(0, 158, 115),
            warning: Color::Rgb(230, 159, 0),
            diff_add: Color::Rgb(124, 199, 240),
            diff_del: Color::Rgb(245, 158, 86),
            border: Color::Rgb(39, 47, 61),
            divider: Color::Rgb(51, 62, 80),
        },
        "tokyo night" => AntigravityPreviewPalette {
            resolved_name: "tokyo night",
            bg: Color::Rgb(8, 9, 13),
            fg: Color::Rgb(192, 202, 245),
            muted: Color::Rgb(113, 123, 167),
            accent: Color::Rgb(99, 153, 254),
            accent_text: Color::Rgb(8, 9, 13),
            mode: Color::Rgb(255, 141, 76),
            tool: Color::Rgb(187, 154, 247),
            success: Color::Rgb(134, 201, 80),
            warning: Color::Rgb(224, 175, 104),
            diff_add: Color::Rgb(134, 201, 80),
            diff_del: Color::Rgb(247, 118, 142),
            border: Color::Rgb(39, 45, 70),
            divider: Color::Rgb(55, 63, 96),
        },
        "dark" => AntigravityPreviewPalette {
            resolved_name: "dark",
            bg: Color::Rgb(9, 9, 11),
            fg: Color::Rgb(228, 228, 231),
            muted: Color::Rgb(161, 161, 170),
            accent: Color::Rgb(96, 165, 250),
            accent_text: Color::Rgb(9, 9, 11),
            mode: Color::Rgb(251, 146, 60),
            tool: Color::Rgb(56, 189, 248),
            success: Color::Rgb(74, 222, 128),
            warning: Color::Rgb(251, 191, 36),
            diff_add: Color::Rgb(134, 239, 172),
            diff_del: Color::Rgb(252, 165, 165),
            border: Color::Rgb(39, 39, 42),
            divider: Color::Rgb(63, 63, 70),
        },
        _ => AntigravityPreviewPalette {
            resolved_name: "terminal",
            bg: Color::Reset,
            fg: Color::Reset,
            muted: Color::DarkGray,
            accent: Color::Cyan,
            accent_text: Color::Black,
            mode: Color::Yellow,
            tool: Color::Blue,
            success: Color::Green,
            warning: Color::Yellow,
            diff_add: Color::Green,
            diff_del: Color::Red,
            border: Color::DarkGray,
            divider: Color::DarkGray,
        },
    }
}

fn resolve_antigravity_preview_palette(
    cli: &droidgear_core::antigravity::AntigravityCliSettings,
) -> AntigravityPreviewPalette {
    let scheme = cli.color_scheme.as_deref().unwrap_or("terminal");
    if scheme.eq_ignore_ascii_case("adaptive") {
        let dark_target = cli.dark_color_scheme.as_deref().unwrap_or("dark");
        return palette_for_scheme(dark_target);
    }
    palette_for_scheme(scheme)
}

fn draw_antigravity_display_preview(
    frame: &mut Frame,
    cli: &droidgear_core::antigravity::AntigravityCliSettings,
    area: Rect,
) {
    let p = resolve_antigravity_preview_palette(cli);
    let base_style = Style::default().fg(p.fg).bg(p.bg);
    let muted_style = Style::default().fg(p.muted).bg(p.bg);
    let divider_style = Style::default().fg(p.divider).bg(p.bg);

    let scheme_raw = cli.color_scheme.as_deref().unwrap_or("terminal");
    let title = if scheme_raw.eq_ignore_ascii_case("adaptive") {
        format!(" Display Preview (adaptive -> {}) ", p.resolved_name)
    } else {
        format!(" Display Preview ({}) ", p.resolved_name)
    };

    let model_raw = cli
        .model
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or("Gemini 4 Neon (High)");
    let (model_name, model_effort) = match model_raw.rfind('(') {
        Some(idx) if model_raw.ends_with(')') && idx > 0 => (
            model_raw[..idx].trim(),
            Some(
                model_raw[idx + 1..model_raw.len() - 1]
                    .trim()
                    .to_ascii_lowercase(),
            ),
        ),
        _ => (model_raw, None),
    };
    let agent_mode_label = match cli.agent_mode.as_deref() {
        None | Some("auto") => "auto",
        Some("") => "default",
        Some(other) => other,
    };
    let render_mode = match cli.alt_screen_mode.as_deref() {
        Some("always") => "alt-screen",
        Some("never") => "inline",
        _ => "hybrid",
    };
    let verbosity = cli.verbosity.as_deref().unwrap_or("medium");
    let speed = cli.running_light_speed.as_deref().unwrap_or("medium");
    let queued = cli.queued_messages.as_deref().unwrap_or("queue");
    let editor_mode = cli.editor_mode.as_deref().unwrap_or("default");

    let mut lines: Vec<Line> = Vec::new();

    // Header
    let mut header_spans = vec![
        Span::styled(
            "agy",
            Style::default().fg(p.accent).add_modifier(Modifier::BOLD),
        ),
        Span::styled(format!(" [{render_mode}]"), muted_style),
    ];
    if cli.notifications {
        header_spans.push(Span::styled(" [bell]", Style::default().fg(p.warning)));
    }
    lines.push(Line::from(header_spans));
    lines.push(Line::raw(""));

    // User prompt
    lines.push(Line::from(vec![
        Span::styled(
            "› ",
            Style::default().fg(p.accent).add_modifier(Modifier::BOLD),
        ),
        Span::styled("Fix the token refresh race condition", base_style),
    ]));

    // Thinking block
    if cli.show_thinking {
        lines.push(Line::from(vec![Span::styled(
            "  ✦ Thought for 2.1s › Coalescing refresh calls...",
            muted_style.add_modifier(Modifier::ITALIC),
        )]));
    }

    // Tool call + verbosity
    match verbosity {
        "low" => {
            lines.push(Line::from(vec![Span::styled(
                "  ✓ src/auth.ts (+2 -1)",
                Style::default().fg(p.success),
            )]));
        }
        "high" => {
            lines.push(Line::from(vec![
                Span::styled("  ● edit_file(src/auth.ts) ", Style::default().fg(p.tool)),
                Span::styled("+2 -1", Style::default().fg(p.success)),
            ]));
            lines.push(Line::from(vec![Span::styled(
                "  - const token = await refreshToken()",
                Style::default().fg(p.diff_del),
            )]));
            lines.push(Line::from(vec![Span::styled(
                "  + const token = await (inFlight ??= refreshToken())",
                Style::default().fg(p.diff_add),
            )]));
        }
        _ => {
            lines.push(Line::from(vec![
                Span::styled("  ● edit_file(src/auth.ts) ", Style::default().fg(p.tool)),
                Span::styled("+2 -1", Style::default().fg(p.success)),
            ]));
        }
    }

    // Assistant reply
    lines.push(Line::from(vec![Span::styled(
        "  Deduplicated concurrent refreshes.",
        base_style,
    )]));

    // Feedback survey
    if cli.show_feedback_survey {
        lines.push(Line::from(vec![
            Span::styled("  Rate reply: ", muted_style),
            Span::styled("[1] [2] [3]", Style::default().fg(p.accent)),
        ]));
    }

    lines.push(Line::raw(""));

    // Running light & queued mode
    let running_span = if speed == "off" {
        Span::styled("○ Idle indicator off", muted_style)
    } else {
        Span::styled(
            format!("● Running ({speed})"),
            Style::default().fg(p.accent),
        )
    };
    let queued_span = if queued == "send-immediately" {
        Span::styled(" · Send immediately", Style::default().fg(p.warning))
    } else {
        Span::styled(" · Queued (1)", muted_style)
    };
    lines.push(Line::from(vec![running_span, queued_span]));

    // Authentic agy prompt box framed by horizontal rules
    let rule_width = area.width.saturating_sub(4) as usize;
    lines.push(Line::from(Span::styled(
        "─".repeat(rule_width.max(8)),
        divider_style,
    )));

    // Input prompt line
    let mut input_spans: Vec<Span> = Vec::new();
    if editor_mode == "vim" {
        input_spans.push(Span::styled(
            " NORMAL ",
            Style::default()
                .fg(p.accent_text)
                .bg(p.accent)
                .add_modifier(Modifier::BOLD),
        ));
        input_spans.push(Span::raw(" "));
    }
    input_spans.push(Span::styled(
        "❯ ",
        Style::default().fg(p.accent).add_modifier(Modifier::BOLD),
    ));
    input_spans.push(Span::styled("Ask Antigravity...", muted_style));
    lines.push(Line::from(input_spans));

    // Bottom prompt divider with inline `ctx 24%`
    let indicators = cli.usage_indicators.as_slice();
    let show_context = indicators.iter().any(|item| item == "context");
    let show_quota = indicators.iter().any(|item| item == "quota");
    let show_reset = indicators.iter().any(|item| item == "reset");

    if show_context {
        let prefix_len = rule_width.saturating_sub(12).max(4);
        lines.push(Line::from(vec![
            Span::styled("─".repeat(prefix_len), divider_style),
            Span::styled(" ctx ", muted_style),
            Span::styled("24%", Style::default().fg(p.accent)),
            Span::styled(" ──", divider_style),
        ]));
    } else {
        lines.push(Line::from(Span::styled(
            "─".repeat(rule_width.max(8)),
            divider_style,
        )));
    }

    // Status line (`auto · Gemini 4 Neon · high · █ 81%(5d)`)
    let mut status_spans: Vec<Span> = vec![
        Span::styled(agent_mode_label, Style::default().fg(p.mode)),
        Span::styled(format!(" · {model_name}"), muted_style),
    ];
    if let Some(effort) = model_effort {
        status_spans.push(Span::styled(format!(" · {effort}"), muted_style));
    }
    if show_quota {
        status_spans.push(Span::styled(" · ", muted_style));
        let quota_text = if show_reset { "█ 81%(5d)" } else { "█ 81%" };
        status_spans.push(Span::styled(quota_text, Style::default().fg(p.success)));
    } else if show_reset {
        status_spans.push(Span::styled(" · ", muted_style));
        status_spans.push(Span::styled("resets 5d", Style::default().fg(p.success)));
    }
    if cli.use_g1_credits {
        status_spans.push(Span::styled(" · ", muted_style));
        status_spans.push(Span::styled("G1", Style::default().fg(p.warning)));
    }
    lines.push(Line::from(status_spans));

    // Tip footer
    if cli.show_tips {
        lines.push(Line::from(vec![Span::styled(
            "Tip: Type /model to switch models.",
            muted_style,
        )]));
    }

    let preview_block = Block::default()
        .borders(Borders::ALL)
        .padding(Padding::horizontal(1))
        .title(title)
        .border_style(Style::default().fg(p.border))
        .style(base_style);

    let paragraph = Paragraph::new(lines)
        .block(preview_block)
        .style(base_style)
        .wrap(Wrap { trim: false });
    frame.render_widget(paragraph, area);
}

fn draw_antigravity_config(frame: &mut Frame, app: &app::App, area: Rect) {
    let t = theme();
    let cli = app
        .antigravity_config
        .as_ref()
        .map(|c| c.cli.clone())
        .unwrap_or_default();

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(2)].as_ref())
        .split(area);

    let agent_mode_label = match cli.agent_mode.as_deref() {
        None => "(unset / auto)",
        Some("") => "default",
        Some(v) => v,
    };

    let rows: Vec<(&str, String)> = vec![
        (
            "Default Model",
            cli.model.clone().unwrap_or_else(|| "(default)".to_string()),
        ),
        (
            "Orchestrator Planner",
            cli.orchestrator_planner
                .clone()
                .unwrap_or_else(|| "(default)".to_string()),
        ),
        (
            "Orchestrator Executor",
            cli.orchestrator_executor
                .clone()
                .unwrap_or_else(|| "(default)".to_string()),
        ),
        ("Agent Mode", agent_mode_label.to_string()),
        (
            "Tool Permission",
            cli.tool_permission
                .clone()
                .unwrap_or_else(|| "request-review".to_string()),
        ),
        (
            "Artifact Review Policy",
            cli.artifact_review_policy
                .clone()
                .unwrap_or_else(|| "asks-for-review".to_string()),
        ),
        (
            "Terminal Sandbox",
            if cli.enable_terminal_sandbox {
                "on"
            } else {
                "off"
            }
            .to_string(),
        ),
        (
            "Non-Workspace Access",
            if cli.allow_non_workspace_access {
                "on"
            } else {
                "off"
            }
            .to_string(),
        ),
        (
            "Color Scheme",
            cli.color_scheme
                .clone()
                .unwrap_or_else(|| "terminal".to_string()),
        ),
        (
            "Rendering Mode",
            cli.alt_screen_mode
                .clone()
                .unwrap_or_else(|| "default".to_string()),
        ),
        (
            "Verbosity",
            cli.verbosity
                .clone()
                .unwrap_or_else(|| "medium".to_string()),
        ),
        (
            "Animation Speed",
            cli.running_light_speed
                .clone()
                .unwrap_or_else(|| "medium".to_string()),
        ),
        (
            "Show Thinking",
            if cli.show_thinking { "on" } else { "off" }.to_string(),
        ),
        (
            "Notifications",
            if cli.notifications { "on" } else { "off" }.to_string(),
        ),
        (
            "Use AI Credits",
            if cli.use_g1_credits { "on" } else { "off" }.to_string(),
        ),
        (
            "Queued Messages",
            cli.queued_messages
                .clone()
                .unwrap_or_else(|| "queue".to_string()),
        ),
        (
            "Picker Grouping",
            cli.picker_grouping
                .clone()
                .unwrap_or_else(|| "none".to_string()),
        ),
        (
            "Editor Mode",
            cli.editor_mode
                .clone()
                .unwrap_or_else(|| "default".to_string()),
        ),
    ];

    let items: Vec<ListItem> = rows
        .into_iter()
        .map(|(label, val)| {
            ListItem::new(Line::from(vec![
                Span::styled(format!("{label:<24}"), t.dim_style()),
                Span::raw(val),
            ]))
        })
        .collect();

    let list = List::new(items)
        .block(block(crumb_title(app, "Antigravity CLI Settings")))
        .highlight_style(t.selected_row_style());

    if chunks[0].width >= 96 {
        let body = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(58), Constraint::Percentage(42)].as_ref())
            .split(chunks[0]);
        render_list(frame, list, body[0], Some(app.antigravity_cli_field_index));
        draw_antigravity_display_preview(frame, &cli, body[1]);
    } else {
        render_list(
            frame,
            list,
            chunks[0],
            Some(app.antigravity_cli_field_index),
        );
    }

    let help = help_paragraph("Up/Down: select  Enter/Space: edit/toggle  r: refresh  q/Esc: back");
    frame.render_widget(help, chunks[1]);
}

fn draw_antigravity_desktop(frame: &mut Frame, app: &app::App, area: Rect) {
    let t = theme();
    let cfg = app.antigravity_config.clone().unwrap_or_default();

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints(
            [
                Constraint::Min(0),
                Constraint::Length(5),
                Constraint::Length(2),
            ]
            .as_ref(),
        )
        .split(area);

    let rows: Vec<(&str, String)> = vec![
        (
            "Permission Preset",
            cfg.desktop
                .permission_preset
                .unwrap_or_else(|| "(unset)".to_string()),
        ),
        (
            "Auto Execution Policy",
            cfg.desktop
                .auto_execution_policy
                .unwrap_or_else(|| "(unset)".to_string()),
        ),
        (
            "Non-Workspace Access",
            cfg.desktop
                .non_workspace_file_access_policy
                .unwrap_or_else(|| "(unset)".to_string()),
        ),
        (
            "Terminal Sandbox",
            cfg.desktop
                .enable_terminal_sandbox
                .map(|b| if b { "on" } else { "off" })
                .unwrap_or("(unset)")
                .to_string(),
        ),
        (
            "Enable ADC Auth",
            cfg.desktop
                .enable_adc
                .map(|b| if b { "on" } else { "off" })
                .unwrap_or("(unset)")
                .to_string(),
        ),
        (
            "Remote Control Hostname",
            cfg.desktop
                .remote_control_hostname
                .unwrap_or_else(|| "(unset)".to_string()),
        ),
    ];

    let items: Vec<ListItem> = rows
        .into_iter()
        .map(|(label, val)| {
            ListItem::new(Line::from(vec![
                Span::styled(format!("{label:<26}"), t.dim_style()),
                Span::raw(val),
            ]))
        })
        .collect();

    let list = List::new(items)
        .block(block(crumb_title(app, "Antigravity Desktop & Shared")))
        .highlight_style(t.selected_row_style());
    render_list(
        frame,
        list,
        chunks[0],
        Some(app.antigravity_desktop_field_index),
    );

    let plugin_text = if cfg.plugins.is_empty() {
        "No plugins recorded in ~/.gemini/config/config.json".to_string()
    } else {
        cfg.plugins
            .iter()
            .map(|p| format!("{} [{}]", p.name, if p.enabled { "on" } else { "off" }))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let plugins_widget = Paragraph::new(plugin_text)
        .block(block("Plugins (read-only)".to_string()))
        .wrap(Wrap { trim: true });
    frame.render_widget(plugins_widget, chunks[1]);

    let help = help_paragraph("Up/Down: select  Enter/Space: edit/toggle  r: refresh  q/Esc: back");
    frame.render_widget(help, chunks[2]);
}

fn draw_antigravity_workspaces(frame: &mut Frame, app: &app::App, area: Rect) {
    let t = theme();
    let workspaces = app
        .antigravity_config
        .as_ref()
        .map(|c| c.cli.trusted_workspaces.clone())
        .unwrap_or_default();

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(2)].as_ref())
        .split(area);

    let mut items: Vec<ListItem> = workspaces
        .iter()
        .map(|path| ListItem::new(Line::from(Span::raw(path.clone()))))
        .collect();
    if items.is_empty() {
        items.push(ListItem::new(Line::from(Span::styled(
            "No trusted workspaces recorded",
            t.placeholder_style(),
        ))));
    }

    let selected = (!workspaces.is_empty()).then_some(app.antigravity_workspaces_index);
    let list = List::new(items)
        .block(block(crumb_title(app, "Antigravity Trusted Workspaces")))
        .highlight_style(t.selected_row_style());
    render_list(frame, list, chunks[0], selected);

    let help = help_paragraph("Up/Down: select  a: add  d: remove  r: refresh  q/Esc: back");
    frame.render_widget(help, chunks[1]);
}

fn draw_antigravity_permissions(frame: &mut Frame, app: &app::App, area: Rect) {
    let t = theme();
    let rows = app.antigravity_permission_rows();

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(2)].as_ref())
        .split(area);

    let mut items: Vec<ListItem> = rows
        .iter()
        .map(|(bucket, rule)| {
            let tag_style = match bucket.as_str() {
                "deny" => t.warning_fg_style(),
                "ask" => t.key_style(),
                _ => t.success_fg_style(),
            };
            ListItem::new(Line::from(vec![
                Span::styled(format!("[{bucket:<5}] "), tag_style),
                Span::raw(rule.clone()),
            ]))
        })
        .collect();
    if items.is_empty() {
        items.push(ListItem::new(Line::from(Span::styled(
            "No global permission rules configured",
            t.placeholder_style(),
        ))));
    }

    let selected = (!rows.is_empty()).then_some(app.antigravity_permissions_index);
    let list = List::new(items)
        .block(block(crumb_title(app, "Antigravity Permissions")))
        .highlight_style(t.selected_row_style());
    render_list(frame, list, chunks[0], selected);

    let help = help_paragraph("a: +allow  s: +ask  x: +deny  d: remove  r: refresh  q/Esc: back");
    frame.render_widget(help, chunks[1]);
}

fn draw_antigravity_mcp(frame: &mut Frame, app: &app::App, area: Rect) {
    let t = theme();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(2)].as_ref())
        .split(area);

    let mut items: Vec<ListItem> = app
        .antigravity_mcp_servers
        .iter()
        .map(|server| {
            let status_span = if server.config.disabled {
                Span::styled("[off] ", t.dim_style())
            } else {
                Span::styled("[on]  ", t.success_fg_style())
            };
            let transport = match server.config.transport {
                droidgear_core::antigravity_mcp::AntigravityMcpTransport::Stdio => "stdio",
                droidgear_core::antigravity_mcp::AntigravityMcpTransport::Http => "http",
            };
            let target = match server.config.transport {
                droidgear_core::antigravity_mcp::AntigravityMcpTransport::Stdio => {
                    server.config.command.clone().unwrap_or_default()
                }
                droidgear_core::antigravity_mcp::AntigravityMcpTransport::Http => {
                    server.config.url.clone().unwrap_or_default()
                }
            };
            ListItem::new(Line::from(vec![
                status_span,
                Span::raw(format!("{:<18} ", server.name)),
                Span::styled(format!("[{transport}] "), t.key_style()),
                Span::styled(target, t.dim_style()),
            ]))
        })
        .collect();
    if items.is_empty() {
        items.push(ListItem::new(Line::from(Span::styled(
            "No shared MCP servers in ~/.gemini/config/mcp_config.json",
            t.placeholder_style(),
        ))));
    }

    let selected = (!app.antigravity_mcp_servers.is_empty()).then_some(app.antigravity_mcp_index);
    let list = List::new(items)
        .block(block(crumb_title(app, "Antigravity Shared MCP")))
        .highlight_style(t.selected_row_style());
    render_list(frame, list, chunks[0], selected);

    let help = help_paragraph(
        "a: +stdio  h: +http  Space: toggle  Enter/e: edit JSON  d: delete  r: refresh  q/Esc: back",
    );
    frame.render_widget(help, chunks[1]);
}

fn draw_antigravity_sessions(frame: &mut Frame, app: &app::App, area: Rect) {
    let t = theme();
    let filtered = app.antigravity_filtered_sessions();

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(2)].as_ref())
        .split(area);

    let mut items: Vec<ListItem> = filtered
        .iter()
        .enumerate()
        .map(|(i, session)| {
            let selected = i == app.antigravity_sessions_index;
            let src_badge = if session.source == "desktop" {
                "[Desktop]"
            } else {
                "[CLI]    "
            };
            let time_span = if selected {
                Span::raw(format!("[{}]", format_epoch_minutes(session.modified_at)))
            } else {
                Span::styled(
                    format!("[{}]", format_epoch_minutes(session.modified_at)),
                    t.dim_style(),
                )
            };
            ListItem::new(Line::from(vec![
                Span::styled(format!("{src_badge} "), t.key_style()),
                Span::raw(session.title.clone()),
                Span::raw("  "),
                time_span,
                Span::raw("  "),
                Span::styled(session.project.clone(), t.dim_style()),
            ]))
        })
        .collect();
    if items.is_empty() {
        items.push(ListItem::new(Line::from(Span::styled(
            "No Antigravity sessions found",
            t.placeholder_style(),
        ))));
    }

    let subagents_label = if app.antigravity_hide_subagents {
        "hidden"
    } else {
        "shown"
    };
    let title = format!(
        "{} [filter: {}, subagents: {}]",
        crumb_title(app, "Antigravity Sessions"),
        app.antigravity_sessions_filter,
        subagents_label
    );
    let selected = (!filtered.is_empty()).then_some(app.antigravity_sessions_index);
    let list = List::new(items)
        .block(block(title))
        .highlight_style(t.selected_row_style());
    render_list(frame, list, chunks[0], selected);

    let help = help_paragraph(
        "Enter/v: view  V: full trace  e: export  E: batch export  l: resume CLI  f: filter  s: subagents  r: refresh  q/Esc: back",
    );
    frame.render_widget(help, chunks[1]);
}

fn draw_antigravity_cli(frame: &mut Frame, app: &app::App, area: Rect) {
    let t = theme();
    let status = app.antigravity_cli_status.clone().unwrap_or_default();

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(2)].as_ref())
        .split(area);

    let mut lines: Vec<Line> = Vec::new();
    lines.push(Line::from(vec![
        Span::styled("CLI (agy): ", t.dim_style()),
        if status.installed {
            Span::styled(
                format!(
                    "installed ({})",
                    status.version.as_deref().unwrap_or("unknown")
                ),
                t.success_fg_style(),
            )
        } else {
            Span::styled("not installed", t.warning_fg_style())
        },
    ]));
    lines.push(Line::from(vec![
        Span::styled("Desktop App: ", t.dim_style()),
        if status.desktop_installed {
            Span::styled(
                format!(
                    "detected ({})",
                    status
                        .desktop_path
                        .as_deref()
                        .unwrap_or("~/.gemini/antigravity")
                ),
                t.success_fg_style(),
            )
        } else {
            Span::styled("not detected", t.dim_style())
        },
    ]));

    if !status.installed {
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled("Install commands:", t.key_style())));
        for cmd in droidgear_core::antigravity_cli::agy_install_commands() {
            lines.push(Line::from(Span::styled(
                format!("  [{}] {}", cmd.label, cmd.command),
                t.dim_style(),
            )));
        }
    }

    if let Some(quota) = app.antigravity_quota.as_ref() {
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled("Quota Usage:", t.key_style())));
        for group in &quota.groups {
            lines.push(Line::from(Span::raw(format!("  {}", group.name))));
            for bucket in &group.buckets {
                let pct = (bucket.remaining_fraction * 100.0).round() as u32;
                let value = if bucket.disabled {
                    "disabled".to_string()
                } else {
                    format!("{pct}%")
                };
                let reset = bucket
                    .reset_time
                    .as_deref()
                    .map(|r| format!(" (resets {r})"))
                    .unwrap_or_default();
                lines.push(Line::from(Span::styled(
                    format!("    - {}: {value}{reset}", bucket.name),
                    t.dim_style(),
                )));
            }
        }
    }

    if !app.antigravity_models.is_empty() {
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            format!("Available Models ({}):", app.antigravity_models.len()),
            t.key_style(),
        )));
        for m in app.antigravity_models.iter().take(12) {
            lines.push(Line::from(Span::styled(
                format!("  {}  ({})", m.label, m.id),
                t.dim_style(),
            )));
        }
    }

    let body = Paragraph::new(lines)
        .block(block(crumb_title(app, "Antigravity CLI & Quota")))
        .wrap(Wrap { trim: true });
    frame.render_widget(body, chunks[0]);

    let help = help_paragraph(
        "Enter/l: run agy  u: check quota  m: list models  r: re-detect  q/Esc: back",
    );
    frame.render_widget(help, chunks[1]);
}
