use crate::app::{App, Mode};
use ratatui::{
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, Paragraph},
    Frame,
};

pub fn draw(f: &mut Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),  // Header/status
            Constraint::Min(10),    // Messages
            Constraint::Length(3),  // Input
            Constraint::Length(2),  // Help
        ])
        .split(f.area());

    // Header with current contact and status
    let contact_name = app.current_contact
        .as_ref()
        .map(|(name, _)| name.as_str())
        .unwrap_or("No contact selected");
    
    let header = Paragraph::new(vec![
        Line::from(vec![
            Span::raw("Chat with: "),
            Span::styled(contact_name, Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
            Span::raw(" | "),
            Span::styled(&app.status, Style::default().fg(Color::Yellow)),
        ]),
    ])
    .block(Block::default().borders(Borders::ALL).title("Nostr Chat"));
    f.render_widget(header, chunks[0]);

    // Split middle section for contacts sidebar and messages
    let middle = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(20), Constraint::Min(40)])
        .split(chunks[1]);

    // Contacts sidebar
    let contacts: Vec<ListItem> = app.contacts_list
        .iter()
        .enumerate()
        .map(|(i, (name, _))| {
            let style = if i == app.contact_index {
                Style::default().fg(Color::Black).bg(Color::Cyan)
            } else {
                Style::default()
            };
            ListItem::new(name.as_str()).style(style)
        })
        .collect();
    
    let contacts_list = List::new(contacts)
        .block(Block::default().borders(Borders::ALL).title("Contacts"));
    f.render_widget(contacts_list, middle[0]);

    // Messages area
    let messages = app.current_messages();
    let msg_items: Vec<ListItem> = messages
        .iter()
        .map(|msg| {
            let (prefix, style) = if msg.is_outgoing {
                ("You", Style::default().fg(Color::Green))
            } else {
                let name = app.get_contact_name(&msg.from);
                // We need to return owned data
                (name.leak() as &str, Style::default().fg(Color::Blue))
            };
            
            let time = format_timestamp(msg.timestamp.as_u64());
            
            ListItem::new(Line::from(vec![
                Span::styled(format!("[{}] ", time), Style::default().fg(Color::DarkGray)),
                Span::styled(format!("{}: ", prefix), style),
                Span::raw(&msg.content),
            ]))
        })
        .collect();
    
    let messages_widget = List::new(msg_items)
        .block(Block::default().borders(Borders::ALL).title("Messages"));
    f.render_widget(messages_widget, middle[1]);

    // Input area
    let input_title = match app.mode {
        Mode::Input => "Message (Esc to cancel)",
        Mode::SetContact => "Add Contact (name:npub1...)",
        Mode::Normal => "Press 'i' to type, 'c' to add contact",
    };
    
    let input_text = match app.mode {
        Mode::SetContact => &app.contact_input,
        _ => &app.input,
    };
    
    let input_style = match app.mode {
        Mode::Input | Mode::SetContact => Style::default().fg(Color::Yellow),
        Mode::Normal => Style::default(),
    };
    
    let input = Paragraph::new(input_text.as_str())
        .style(input_style)
        .block(Block::default().borders(Borders::ALL).title(input_title));
    f.render_widget(input, chunks[2]);

    // Show cursor in input mode
    if matches!(app.mode, Mode::Input | Mode::SetContact) {
        let cursor_x = chunks[2].x + input_text.len() as u16 + 1;
        let cursor_y = chunks[2].y + 1;
        f.set_cursor_position((cursor_x, cursor_y));
    }

    // Help bar
    let help_text = match app.mode {
        Mode::Normal => "q:Quit | i:Input | c:Add Contact | Tab:Next Contact | j/k:Scroll",
        Mode::Input => "Enter:Send | Esc:Cancel",
        Mode::SetContact => "Enter:Add | Esc:Cancel | Format: name:npub1...",
    };
    
    let help = Paragraph::new(help_text)
        .style(Style::default().fg(Color::DarkGray));
    f.render_widget(help, chunks[3]);
}

fn format_timestamp(ts: u64) -> String {
    use std::time::{Duration, SystemTime, UNIX_EPOCH};
    
    let datetime = UNIX_EPOCH + Duration::from_secs(ts);
    let now = SystemTime::now();
    
    if let Ok(duration) = now.duration_since(datetime) {
        let secs = duration.as_secs();
        if secs < 60 {
            "now".to_string()
        } else if secs < 3600 {
            format!("{}m ago", secs / 60)
        } else if secs < 86400 {
            format!("{}h ago", secs / 3600)
        } else {
            format!("{}d ago", secs / 86400)
        }
    } else {
        "future".to_string()
    }
}
