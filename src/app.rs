use crate::{
    backup,
    config::Config,
    destination::{Destination, GoogleDrive},
    restore,
};
use anyhow::Result;
use crossterm::{
    event::{self, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph, Wrap},
    Terminal,
};
use std::{
    io,
    path::{Path, PathBuf},
};

pub fn run() -> Result<()> {
    let mut config = Config::load()?;
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;
    let result = ui_loop(&mut terminal, &mut config);
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    result
}

fn ui_loop(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    config: &mut Config,
) -> Result<()> {
    let mut selected = 0usize;
    let mut message = String::from("Choose an action. Press q to quit.");
    let actions = [
        "Create local backup",
        "Upload latest backup to Google Drive",
        "Restore an archive",
        "Save configuration",
        "Quit",
    ];
    loop {
        terminal.draw(|frame| {
            let area = frame.area();
            let layout = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Length(3),
                    Constraint::Min(5),
                    Constraint::Length(4),
                ])
                .split(area);
            frame.render_widget(
                Paragraph::new("Openbot Backuper")
                    .style(
                        Style::default()
                            .fg(Color::Cyan)
                            .add_modifier(Modifier::BOLD),
                    )
                    .block(Block::default().borders(Borders::ALL)),
                layout[0],
            );
            let items = actions
                .iter()
                .map(|action| ListItem::new(*action))
                .collect::<Vec<_>>();
            let mut list_state = ListState::default();
            list_state.select(Some(selected));
            frame.render_stateful_widget(
                List::new(items)
                    .block(Block::default().title("Actions").borders(Borders::ALL))
                    .highlight_style(Style::default().bg(Color::Blue)),
                layout[1],
                &mut list_state,
            );
            frame.render_widget(
                Paragraph::new(message.as_str())
                    .wrap(Wrap { trim: true })
                    .block(Block::default().title("Status").borders(Borders::ALL)),
                layout[2],
            );
        })?;
        if let Event::Key(key) = event::read()? {
            match key.code {
                KeyCode::Char('q') | KeyCode::Esc => break,
                KeyCode::Up => selected = selected.saturating_sub(1),
                KeyCode::Down => selected = (selected + 1).min(actions.len() - 1),
                KeyCode::Enter => match selected {
                    0 => match backup::create_archive(&config.workspace, &config.backup_directory) {
                        Ok((path, manifest)) => { backup::write_manifest(&path, &manifest)?; message = format!("Created {}", path.display()); }
                        Err(error) => message = error.to_string(),
                    },
                    1 => {
                        let latest = latest_archive(&config.backup_directory);
                        match latest {
                            Some(path) => match (GoogleDrive { remote: config.google_drive_remote.clone(), directory: config.google_drive_directory.clone() }).upload(&path) { Ok(()) => message = format!("Uploaded {}", path.display()), Err(error) => message = error.to_string() },
                            None => message = "No local archive found.".to_string(),
                        }
                    }
                    2 => message = "Restore from the command-free TUI is intentionally guarded; place an archive in the backup directory and use the documented restore flow.".to_string(),
                    3 => { config.save()?; message = format!("Saved configuration to {}", Config::path()?.display()); }
                    _ => break,
                },
                _ => {}
            }
        }
    }
    Ok(())
}

fn latest_archive(directory: &PathBuf) -> Option<PathBuf> {
    std::fs::read_dir(directory)
        .ok()?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "zst"))
        .max()
}

#[allow(dead_code)]
fn _restore(archive: &Path, destination: &Path) -> Result<()> {
    restore::restore_archive(archive, destination, None)
}
