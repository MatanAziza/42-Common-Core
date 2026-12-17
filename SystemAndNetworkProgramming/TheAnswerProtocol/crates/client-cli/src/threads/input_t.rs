use std::{
    io::{self, Stdout, Write, stdout},
    sync::Arc,
    time::Duration,
};

use crossterm::{
    cursor::{Hide, MoveToColumn, MoveUp, Show},
    event::{Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, poll, read},
    execute, queue,
    style::{Attribute, Print, SetAttribute},
    terminal::{Clear, ClearType, disable_raw_mode, enable_raw_mode},
};

use crate::{
    colors::Attributes::Reset,
    queue_ops::{check_queue, check_status},
    threads::ResponseQueue,
};

fn manage_pressed_key(
    key: KeyEvent,
    idx: &mut usize,
    h_idx: &mut usize,
    stdoutt: &mut Stdout,
    history: &mut Vec<String>,
    status: &mut String,
) -> Option<Result<String, String>> {
    let mut end = history.len() - 1;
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
            return None;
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
                // MoveToColumn(0),
                Clear(ClearType::CurrentLine),
                Print("\r"),
                Print(status),
                Print("> "),
                Print(&history[end]),
            );
            _ = stdoutt.flush();
            _ = queue!(stdoutt, Print("\r\n"), MoveToColumn(*idx as u16));
            if history[end] == history[*h_idx] && end != *h_idx {
                history.remove(*h_idx);
                end -= 1;
            }
            if !history[end].is_empty() {
                history.push(String::new());
            } else {
                queue!(stdoutt, MoveUp(1)).unwrap();
            }
            *h_idx = history.len() - 1;
            return Some(Ok(history[end].clone()));
        }
        _ => {}
    }
    Some(Err("".to_string()))
}

pub fn input_thread(
    com_input_queue: Arc<ResponseQueue>,
    print_queue: Arc<ResponseQueue>,
) -> io::Result<()> {
    enable_raw_mode()?;
    let mut stdoutt = stdout();
    execute!(stdoutt, Hide)?;
    let mut idx = 0;
    let mut h_idx = 0;
    let mut history: Vec<String> = Vec::new();
    let mut status_str = String::new();
    history.push(String::new());
    loop {
        if poll(Duration::from_millis(1))?
            && let Event::Key(key) = read()?
            && key.kind == KeyEventKind::Press
        {
            match manage_pressed_key(
                key,
                &mut idx,
                &mut h_idx,
                &mut stdoutt,
                &mut history,
                &mut status_str,
            ) {
                Some(Ok(result)) => {
                    let mut input_queue = com_input_queue.queue.lock().unwrap();
                    input_queue.push_back(result);
                    com_input_queue.available.notify_one();
                }
                Some(Err(_)) => {}
                None => {
                    if let Ok(status) = check_status(print_queue.clone())
                        && !status.is_empty()
                    {
                        let mut input_queue = com_input_queue.queue.lock().unwrap();
                        input_queue.push_back("".to_string());
                        com_input_queue.available.notify_one();
                    }
                    let mut input_queue = com_input_queue.queue.lock().unwrap();
                    input_queue.push_back("quit\r".to_string());
                    com_input_queue.available.notify_one();
                }
            }
        }
        let end = history.len() - 1;
        let before = &history[end][..idx];
        let at = &history[end].get(idx..idx + 1).unwrap_or(" ");
        let after = &history[end].get(idx + 1..).unwrap_or("");
        status_str.clear();

        if let Ok(status) = check_status(Arc::clone(&print_queue))
            && !status.is_empty()
        {
            status_str.push_str(format!("[{status}] ").as_str());
        }
        if let Ok(message) = check_queue(Arc::clone(&print_queue)) {
            let mut msg = String::from(&message);
            if message.starts_with("See you next time") {
                msg.pop();
            }
            queue!(
                stdoutt,
                MoveToColumn(0),
                Clear(ClearType::CurrentLine),
                // Print(status_str.clone()),
                // Print(format!("\r\n{:?}\n\r", message.clone())),
                Print(&msg),
            )?;
            if msg.starts_with("See you next time") {
                break;
            }
        }
        queue!(
            stdoutt,
            MoveToColumn(0),
            Clear(ClearType::CurrentLine),
            Print(status_str.clone()),
            Print("\u{1b}[6;97m> "),
            Print(Reset),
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
    // queue!(
    //     stdoutt,
    //     MoveToColumn(0),
    //     Clear(ClearType::CurrentLine),
    //     Print("> "),
    //     Print(&history[history.len() - 1]),
    // )?;
    stdoutt.flush()?;
    queue!(stdoutt, Print("\r\n"))?;
    disable_raw_mode()
}
