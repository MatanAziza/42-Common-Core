use crossterm::{
    cursor::{Hide, MoveDown, MoveToColumn, Show},
    event::{Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, poll, read},
    execute, queue,
    style::{Attribute, Print, SetAttribute},
    terminal::{Clear, ClearType, disable_raw_mode, enable_raw_mode},
};
use std::{
    io,
    io::{Stdout, Write, stdout},
    time::Duration,
};

fn manage_pressed_key(
    key: KeyEvent,
    idx: &mut usize,
    h_idx: &mut usize,
    stdoutt: &mut Stdout,
    history: &mut Vec<String>,
) -> Result<(), ()> {
    let end = history.len() - 1;
    match key.code {
        KeyCode::Right
            if key.modifiers.contains(KeyModifiers::CONTROL) && *idx < history[end].len() =>
        {
            loop {
                *idx += 1;
                if *idx >= history[end].len() || &history[end][*idx..*idx + 1] == " " {
                    break;
                }
            }
        }
        KeyCode::Left if key.modifiers.contains(KeyModifiers::CONTROL) && *idx > 0 => loop {
            *idx -= 1;
            if *idx == 0 || &history[end][*idx..*idx + 1] == " " {
                break;
            }
        },
        KeyCode::Right if *idx < history[end].len() => *idx += 1,
        KeyCode::Left if *idx > 0 => *idx -= 1,
        KeyCode::Down if *h_idx < end => {
            *h_idx += 1;
            history[end].clear();
            let cpy = history[*h_idx].clone();
            if *h_idx != end {
                history[end].insert_str(0, cpy.as_str());
            }
            *idx = history[end].len();
        }
        KeyCode::Up if *h_idx > 0 => {
            *h_idx -= 1;
            *idx = 0;
            history[end].clear();
            let cpy: String = history[*h_idx].clone();
            history[end].push_str(cpy.as_str());
            *idx = history[end].len();
        }
        KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
            history[end].push_str("^C");
            return Err(());
        }
        KeyCode::Char(c) => {
            history[end].insert(*idx, c);
            *idx += 1;
        }
        KeyCode::Backspace if *idx > 0 => {
            history[end].remove(*idx - 1);
            *idx -= 1;
        }
        KeyCode::Delete if *idx < history[end].len() => {
            history[end].remove(*idx);
        }
        KeyCode::Enter => {
            *idx = 0;
            _ = queue!(
                stdoutt,
                MoveToColumn(0),
                Clear(ClearType::CurrentLine),
                Print("> "),
                Print(&history[end]),
            );
            _ = stdoutt.flush();
            _ = queue!(stdoutt, MoveToColumn(*idx as u16), MoveDown(1));
            if history[end] == history[*h_idx] && end != *h_idx {
                history.remove(*h_idx);
            }
            *h_idx = history.len();
            history.push(String::new());
        }
        _ => {}
    }
    Ok(())
}

pub fn input_thread() -> io::Result<()> {
    disable_raw_mode()?;
    enable_raw_mode()?;
    let mut stdoutt = stdout();
    execute!(stdoutt, Hide)?;
    let mut idx = 0;
    let mut h_idx = 0;
    let mut history: Vec<String> = Vec::new();
    history.push(String::new());
    loop {
        if poll(Duration::from_millis(100))?
            && let Event::Key(key) = read()?
            && key.kind == KeyEventKind::Press
        {
            match manage_pressed_key(key, &mut idx, &mut h_idx, &mut stdoutt, &mut history) {
                Ok(_) => {}
                Err(_) => break,
            }
        }
        let end = history.len() - 1;
        let before = &history[end][..idx];
        let at = &history[end].get(idx..idx + 1).unwrap_or(" ");
        let after = &history[end].get(idx + 1..).unwrap_or("");

        queue!(
            stdoutt,
            MoveToColumn(0),
            Clear(ClearType::CurrentLine),
            Print("> "),
            Print(before),
            SetAttribute(Attribute::Reverse),
            Print(at),
            SetAttribute(Attribute::NoReverse),
            Print(after)
        )?;
        stdoutt.flush()?;
        queue!(stdoutt, MoveToColumn(idx as u16))?;
    }
    execute!(stdoutt, Show)?;
    queue!(
        stdoutt,
        MoveToColumn(0),
        Clear(ClearType::CurrentLine),
        Print("> "),
        Print(&history[history.len() - 1]),
    )?;
    stdoutt.flush()?;
    let r = disable_raw_mode();
    println!("\r");
    r
}
