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
    match key.code {
        KeyCode::Right
            if key.modifiers.contains(KeyModifiers::CONTROL) && *idx < history[*h_idx].len() =>
        {
            loop {
                *idx += 1;
                if *idx >= history[*h_idx].len() || &history[*h_idx][*idx..*idx + 1] == " " {
                    break;
                }
            }
        }
        KeyCode::Left if key.modifiers.contains(KeyModifiers::CONTROL) && *idx > 0 => loop {
            *idx -= 1;
            if *idx == 0 || &history[*h_idx][*idx..*idx + 1] == " " {
                break;
            }
        },
        KeyCode::Right if *idx < history[*h_idx].len() => *idx += 1,
        KeyCode::Left if *idx > 0 => *idx -= 1,
        KeyCode::Down if *h_idx < history.len() - 1 => {
            if *h_idx == history.len() - 1 && !history[*h_idx].is_empty() {
                history.push(String::new());
            }
            *h_idx += 1;
            *idx = history[*h_idx].len();
        }
        KeyCode::Up if *h_idx > 0 => {
            *h_idx -= 1;
            *idx = history[*h_idx].len();
        }
        KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
            history[*h_idx].push_str("^C");
            return Err(());
        }
        KeyCode::Char(c) => {
            history[*h_idx].insert(*idx, c);
            *idx += 1;
        }
        KeyCode::Backspace if *idx > 0 => {
            history[*h_idx].remove(*idx - 1);
            *idx -= 1;
        }
        KeyCode::Enter => {
            *idx = 0;
            _ = queue!(
                stdoutt,
                MoveToColumn(0),
                Clear(ClearType::CurrentLine),
                Print("> "),
                Print(&history[*h_idx]),
            );
            _ = stdoutt.flush();
            _ = queue!(stdoutt, MoveToColumn(*idx as u16), MoveDown(1));
            if !history[*h_idx].is_empty() {
                let last_str = history.remove(*h_idx);
                *h_idx = history.len();
                if *h_idx > 0 && history[*h_idx - 1].is_empty() {
                    history.remove(*h_idx - 1);
                }
                history.push(last_str);
                history.push(String::new());
                *h_idx = history.len() - 1;
            }
        }
        _ => {}
    }
    Ok(())
}

fn input_thread() -> io::Result<()> {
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
        let before = &history[h_idx][..idx];
        let at = &history[h_idx].get(idx..idx + 1).unwrap_or(" ");
        let after = &history[h_idx].get(idx + 1..).unwrap_or("");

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
    )?;
    stdoutt.flush()?;
    let r = disable_raw_mode();
    println!("\r");
    r
}

// fn main() {
//     input_thread();
// }
