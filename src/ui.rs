//! All ratatui rendering functions.

use ratatui::{
    buffer::Buffer,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph, Widget},
    Frame,
};

use crate::app::{App, InputMode};

/// Draw the entire TUI for the current frame.
///
/// Layout (top to bottom):
/// 1. Title bar
/// 2. Task list (scrollable)
/// 3. Input bar (visible in Editing mode)
/// 4. Status / help bar
pub fn draw(app: &App, frame: &mut Frame) {
    let area = frame.area();

    // Outer layout: title | tasks | input (conditional) | status
    let show_input = app.mode == InputMode::Editing;

    let constraints = if show_input {
        vec![
            Constraint::Length(3), // title
            Constraint::Min(3),    // tasks
            Constraint::Length(3), // input
            Constraint::Length(1), // status
        ]
    } else {
        vec![
            Constraint::Length(3), // title
            Constraint::Min(3),    // tasks
            Constraint::Length(1), // status
        ]
    };

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints(constraints)
        .split(area);

    // Title
    let title = Paragraph::new("TaskTUI — Terminal Task Manager")
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::ALL));
    frame.render_widget(title, chunks[0]);

    // Task list
    render_tasks(app, chunks[1], frame.buffer_mut());

    if show_input {
        // Input field
        render_input(app, chunks[2], frame.buffer_mut());
        // Status bar
        render_status(app, chunks[3], frame.buffer_mut());
    } else {
        // Status / help bar
        render_status(app, chunks[2], frame.buffer_mut());
    }
}

/// Render the task list into the given area.
///
/// Selected task is highlighted. Completed tasks are shown with
/// strikethrough and dimmed styling.
pub fn render_tasks(app: &App, area: Rect, buf: &mut Buffer) {
    let block = Block::default()
        .title(" Tasks ")
        .borders(Borders::ALL);

    let inner = block.inner(area);
    block.render(area, buf);

    if app.tasks.is_empty() {
        let empty = Paragraph::new("No tasks yet. Press 'a' to add one.")
            .style(Style::default().fg(Color::DarkGray))
            .alignment(Alignment::Center);
        empty.render(inner, buf);
        return;
    }

    // Render each task as a line.
    let max_width = inner.width.saturating_sub(4) as usize; // leave room for prefix

    for (i, task) in app.tasks.iter().enumerate() {
        let y = inner.y + i as u16;
        if y >= inner.y + inner.height {
            break; // clip to visible area
        }

        let is_selected = i == app.selected;
        let prefix = if is_selected { "▶ " } else { "  " };
        let status_marker = if task.completed { "[x] " } else { "[ ] " };

        // Truncate description if too long.
        let max_desc = max_width.saturating_sub(prefix.len() + status_marker.len());
        let description = if task.description.len() > max_desc && max_desc > 3 {
            format!("{}...", &task.description[..max_desc.saturating_sub(3)])
        } else {
            task.description.clone()
        };

        let text = format!("{}{}{}", prefix, status_marker, description);

        let style = if task.completed {
            Style::default()
                .fg(Color::DarkGray)
                .add_modifier(Modifier::DIM)
                .add_modifier(Modifier::CROSSED_OUT)
        } else if is_selected {
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::White)
        };

        // Override background for selected row.
        let final_style = if is_selected {
            style.bg(Color::DarkGray)
        } else {
            style
        };

        let line = Line::from(Span::styled(text, final_style));
        let para = Paragraph::new(line);
        let row_area = Rect::new(inner.x, y, inner.width, 1);
        para.render(row_area, buf);
    }
}

/// Render the text input widget (shown only in Editing mode).
fn render_input(app: &App, area: Rect, buf: &mut Buffer) {
    let input_text = format!("Add task: {}", app.input);
    let input_widget = Paragraph::new(input_text)
        .style(Style::default().fg(Color::Cyan))
        .block(Block::default().borders(Borders::ALL).title(" New Task "));
    input_widget.render(area, buf);
}

/// Render the status / help bar at the bottom.
fn render_status(app: &App, area: Rect, buf: &mut Buffer) {
    let text = if let Some(ref msg) = app.status_message {
        Line::from(Span::styled(msg.as_str(), Style::default().fg(Color::Red)))
    } else if app.mode == InputMode::Editing {
        Line::from(Span::styled(
            " Enter: confirm  Esc: cancel  Backspace: delete char",
            Style::default().fg(Color::DarkGray),
        ))
    } else {
        Line::from(Span::styled(
            " a: add  Space: toggle  d/Del: delete  j/k: navigate  q: quit",
            Style::default().fg(Color::DarkGray),
        ))
    };
    let status = Paragraph::new(text).alignment(Alignment::Left);
    // Clear the line first.
    Clear.render(area, buf);
    status.render(area, buf);
}