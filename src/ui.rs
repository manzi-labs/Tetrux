use ratatui::Frame;
use ratatui::layout::{Constraint, Flex, Layout};
use ratatui::style::Stylize;
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

pub fn render_centered(frame: &mut Frame, lines: Vec<Line>) {
    let height = lines.len() as u16;
    let [area] = Layout::vertical([Constraint::Length(height)])
        .flex(Flex::Center)
        .areas(frame.area());
    frame.render_widget(Paragraph::new(lines).centered(), area);
}

pub fn render_placeholder(frame: &mut Frame, label: &str) {
    render_centered(frame, vec![Line::from(label), Line::from("b to go back").dim()]);
}

pub fn render_list(
    frame: &mut Frame,
    title: &str,
    labels: &[&str],
    selected: usize,
    hint: Option<&str>,
) {
    let width = labels.iter().map(|label| label.len()).max().unwrap_or(0);
    let mut lines = vec![Line::from(title).bold().cyan(), Line::from("")];

    for (i, label) in labels.iter().enumerate() {
        lines.push(if i == selected {
            Line::from(format!("> {label:<width$} <")).yellow().bold()
        } else {
            Line::from(format!("  {label:<width$}  "))
        });
    }

    if let Some(hint) = hint {
        lines.push(Line::from(""));
        lines.push(Line::from(hint).dim());
    }

    render_centered(frame, lines);
}
