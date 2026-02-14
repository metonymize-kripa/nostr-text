mod app;
mod config;
mod nostr_client;
mod ui;

use anyhow::Result;
use app::App;
use crossterm::{
    event::{DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyModifiers},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use futures::StreamExt;
use ratatui::{backend::CrosstermBackend, Terminal};
use std::env;
use std::io;
use std::time::Duration;

#[tokio::main]
async fn main() -> Result<()> {
    // Parse --profile argument
    let args: Vec<String> = env::args().collect();
    let mut profile: Option<String> = None;
    
    let mut i = 1;
    while i < args.len() {
        if args[i] == "--profile" || args[i] == "-p" {
            if i + 1 < args.len() {
                profile = Some(args[i + 1].clone());
                i += 2;
                continue;
            }
        } else if args[i].starts_with("--profile=") {
            profile = Some(args[i].strip_prefix("--profile=").unwrap().to_string());
        } else if args[i] == "--help" || args[i] == "-h" {
            println!("Nostr Chat TUI");
            println!();
            println!("Usage: nostr-chat [OPTIONS]");
            println!();
            println!("Options:");
            println!("  -p, --profile <NAME>  Use a named profile (separate identity)");
            println!("  -h, --help            Show this help");
            println!();
            println!("Examples:");
            println!("  nostr-chat                  # Default profile");
            println!("  nostr-chat --profile alice  # Use 'alice' profile");
            println!("  nostr-chat -p bob           # Use 'bob' profile");
            return Ok(());
        }
        i += 1;
    }
    
    config::set_profile(profile);
    
    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Create app
    let mut app = App::new().await?;
    
    // Run the app
    let res = run_app(&mut terminal, &mut app).await;

    // Restore terminal
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    if let Err(err) = res {
        println!("Error: {:?}", err);
    }

    Ok(())
}

async fn run_app<B: ratatui::backend::Backend>(
    terminal: &mut Terminal<B>,
    app: &mut App,
) -> Result<()> {
    let mut event_stream = crossterm::event::EventStream::new();
    
    loop {
        // Draw UI
        terminal.draw(|f| ui::draw(f, app))?;

        // Handle events with timeout to allow checking for new messages
        tokio::select! {
            // Check for incoming Nostr messages
            msg = app.recv_message() => {
                if let Some(msg) = msg {
                    app.add_message(msg);
                }
            }
            // Handle terminal events
            event = event_stream.next() => {
                if let Some(Ok(event)) = event {
                    match event {
                        Event::Key(key) => {
                            if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
                                return Ok(());
                            }
                            
                            match app.mode {
                                app::Mode::Normal => match key.code {
                                    KeyCode::Char('q') => return Ok(()),
                                    KeyCode::Char('i') => app.mode = app::Mode::Input,
                                    KeyCode::Char('c') => app.mode = app::Mode::SetContact,
                                    KeyCode::Up | KeyCode::Char('k') => app.scroll_up(),
                                    KeyCode::Down | KeyCode::Char('j') => app.scroll_down(),
                                    KeyCode::Tab => app.next_contact(),
                                    _ => {}
                                },
                                app::Mode::Input => match key.code {
                                    KeyCode::Enter => {
                                        app.send_message().await?;
                                    }
                                    KeyCode::Char(c) => app.input.push(c),
                                    KeyCode::Backspace => { app.input.pop(); }
                                    KeyCode::Esc => app.mode = app::Mode::Normal,
                                    _ => {}
                                },
                                app::Mode::SetContact => match key.code {
                                    KeyCode::Enter => {
                                        app.add_contact_from_input().await?;
                                        app.mode = app::Mode::Normal;
                                    }
                                    KeyCode::Char(c) => app.contact_input.push(c),
                                    KeyCode::Backspace => { app.contact_input.pop(); }
                                    KeyCode::Esc => {
                                        app.contact_input.clear();
                                        app.mode = app::Mode::Normal;
                                    }
                                    _ => {}
                                },
                            }
                        }
                        _ => {}
                    }
                }
            }
            // Timeout to keep UI responsive
            _ = tokio::time::sleep(Duration::from_millis(100)) => {
                app.check_status_update().await;
            }
        }
    }
}
