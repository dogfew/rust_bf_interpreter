use ratatui::crossterm::event;
use ratatui::layout::Constraint::{Length, Min, Percentage};
use ratatui::layout::Layout;
use ratatui::widgets::Wrap;
use ratatui::{
    crossterm::event::{Event, KeyCode}, 
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, Paragraph},
    DefaultTerminal,
    Frame,
};
use std::time::Duration;

pub fn update(
    terminal: &mut DefaultTerminal,
    code: &[u8],
    memory: &[u8],
    input: &[u8],
    output: &[u8],
    code_ptr: usize,
    ptr: usize,
    ask_user_input: bool,
) -> (u8, bool) {
    // loop {
    terminal
        .draw(|frame| draw(frame, code, memory, input, output, code_ptr, ptr))
        .unwrap();
    let (user_input, terminate) = handle_events(ask_user_input);
    (user_input, terminate)
}

pub fn handle_events(ask_user_input: bool) -> (u8, bool) {
    if event::poll(Duration::from_millis(0)).unwrap() || ask_user_input {
        if let Event::Key(key) = event::read().unwrap() {
            match key.code {
                KeyCode::Esc => return (0x00, true),
                KeyCode::Enter => return (0x00, false),
                KeyCode::Backspace => return (0x0a, false),
                KeyCode::Char(char) => return (char as u8, false),
                _ => (),
            }
        }
    }
    (0x00, false)
}
fn draw(
    frame: &mut Frame,
    code: &[u8],
    memory: &[u8],
    input: &[u8],
    output: &[u8],
    code_ptr: usize,
    ptr: usize,
) {
    let vertical = Layout::vertical([Length(1), Min(0)]);
    let horizontal = Layout::horizontal([Percentage(50), Percentage(50)]);
    let vertical2 = Layout::vertical([Percentage(50), Percentage(50)]);
    let vertical1 = Layout::vertical([Percentage(70), Percentage(30)]);
    let [title_area, main_area] = vertical.areas(frame.area());
    let [left_area, right_area] = horizontal.areas(main_area);
    let [upper_left_area, down_left_area] = vertical1.areas(left_area);
    let [upper_right_area, down_right_area] = vertical2.areas(right_area);

    // Title
    frame.render_widget(
        Block::bordered().title(Line::from("BF Interpreter").centered()),
        title_area,
    );

    // Code
    let style = Style::default().bg(Color::Black).fg(Color::White);
    let code_text = Line::from(
        code.iter()
            .enumerate()
            .map(|(pos, byte)| {
                let c = format!("{}", char::from(*byte));
                if pos == code_ptr {
                    Span::styled(c, Style::new().fg(Color::Red))
                } else {
                    Span::raw(c)
                }
            })
            .collect::<Vec<_>>(),
    );
    frame.render_widget(
        Paragraph::new(code_text)
            .block(Block::bordered().title(Line::from("Code").centered()))
            .wrap(Wrap { trim: true }),
        upper_left_area,
    );

    // // Memory
    // let memory_text = Line::from(memory_text);
    let memory_text = Line::from(
        memory
            .iter()
            .enumerate()
            .map(|(pos, byte)| {
                let c = format!("{byte:02x} ");
                if pos == ptr {
                    Span::styled(c, Style::new().fg(Color::Yellow))
                } else {
                    Span::raw(c)
                }
            })
            .collect::<Vec<_>>(),
    );
    frame.render_widget(
        Paragraph::new(memory_text)
            .block(Block::bordered().title(Line::from("Memory").centered()))
            .wrap(Wrap { trim: true }),
        upper_right_area,
    );

    // // Input
    let input_text = Line::from(
        input
            .iter()
            .map(|byte| Span::raw(format!("{:02x} ", *byte)))
            .collect::<Vec<_>>(),
    );
    frame.render_widget(
        Paragraph::new(input_text)
            .block(Block::bordered().title(Line::from("Input").centered()))
            .wrap(Wrap { trim: true }),
        down_left_area,
    );

    // // Output
    let output_text = Line::from(
        output
            .iter()
            .map(|byte| Span::raw(format!("{}", char::from(*byte))))
            .collect::<Vec<_>>(),
    );
    frame.render_widget(
        Paragraph::new(output_text)
            .block(Block::bordered().title(Line::from("Output").centered()))
            .wrap(Wrap { trim: true }),
        down_right_area,
    );
}
