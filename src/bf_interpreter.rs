use crate::tui;
use ratatui::DefaultTerminal;
use std::thread::sleep;
use std::time::Duration;

const MOVE_RIGHT: char = '>';
const MOVE_LEFT: char = '<';
const ADD: char = '+';
const SUB: char = '-';
const START_LOOP: char = '[';
const END_LOOP: char = ']';
const PRINT: char = '.';
const INPUT: char = ',';

const MAX_MEMORY_SIZE: usize = 0xffff;
const MAX_INSTRUCTIONS: usize = 0xfffff;

pub struct BFInterpreter {
    code: Vec<u8>,
    sleep_time: u64,
}

impl BFInterpreter {
    pub fn new(source_code: &[u8], sleep_time: u64) -> BFInterpreter {
        let mut counter: usize = 0;
        let mut result_code: Vec<u8> = vec![];
        for opcode in source_code {
            match char::from(*opcode) {
                START_LOOP => {
                    counter += 1;
                    result_code.push(*opcode);
                }
                END_LOOP => {
                    assert_ne!(counter, 0);
                    counter -= 1;
                    result_code.push(*opcode);
                }
                MOVE_RIGHT | MOVE_LEFT | ADD | SUB | PRINT | INPUT => {
                    result_code.push(*opcode);
                }
                _ => (),
            }
        }
        assert_eq!(counter, 0, "Incorrect brackers");
        BFInterpreter {
            code: result_code,
            sleep_time,
        }
    }
}

impl BFInterpreter {
    fn update_terminal(
        &self,
        term: &mut DefaultTerminal,
        memory: &[u8],
        code_ptr: usize,
        ptr: usize,
        outputs: &[u8],
        inputs: &[u8],
        ask_user_input: bool,
    ) -> (u8, bool) {
        let res = tui::update(
            term,
            &self.code,
            memory,
            inputs,
            outputs,
            code_ptr,
            ptr,
            ask_user_input,
        );
        sleep(Duration::from_millis(self.sleep_time));
        res
    }
}

impl BFInterpreter {
    pub fn run(&self, term: &mut DefaultTerminal) {
        let code = &self.code;
        let mut code_ptr = 0;

        let mut memory = vec![0];
        let mut ptr = 0;

        let mut loop_ptr_stack = vec![];
        let mut inputs = vec![];
        let mut outputs = vec![];

        let mut instructions_processed = 0;
        self.update_terminal(term, &memory, code_ptr, ptr, &outputs, &inputs, true);
        while code_ptr != code.len() {
            let opcode = code[code_ptr] as char;
            let ask_user_input = opcode == INPUT;
            let (user_input, terminate) = if self.sleep_time != 0 || ask_user_input {
                self.update_terminal(
                    term,
                    &memory,
                    code_ptr,
                    ptr,
                    &outputs,
                    &inputs,
                    ask_user_input,
                )
            } else {
                (0, false)
            };
            if terminate {
                return;
            };

            match opcode {
                ADD => {
                    memory[ptr] = memory[ptr].wrapping_add(1);
                    code_ptr += 1;
                }
                SUB => {
                    memory[ptr] = memory[ptr].wrapping_sub(1);
                    code_ptr += 1;
                }
                MOVE_LEFT => {
                    assert_ne!(ptr, 0, "Attempted to move ptr at 0 to left");
                    ptr -= 1;
                    code_ptr += 1;
                }
                MOVE_RIGHT => {
                    ptr += 1;
                    if ptr == memory.len() {
                        assert_ne!(
                            ptr, MAX_MEMORY_SIZE,
                            "Memory limti reached: {MAX_MEMORY_SIZE}"
                        );
                        memory.push(0);
                    }
                    code_ptr += 1;
                }
                START_LOOP => {
                    if memory[ptr] != 0 {
                        loop_ptr_stack.push(code_ptr);
                        code_ptr += 1;
                    } else {
                        let mut brackets_counter: usize = 0;
                        loop {
                            let opcode = code[code_ptr] as char;
                            code_ptr += 1;
                            match opcode {
                                START_LOOP => {
                                    brackets_counter += 1;
                                }
                                END_LOOP => {
                                    brackets_counter -= 1;
                                    if brackets_counter == 0 {
                                        break;
                                    }
                                }
                                _ => (),
                            }
                        }
                    }
                }
                END_LOOP => match loop_ptr_stack.pop() {
                    Some(loop_start_code_ptr) => {
                        if code[code_ptr] == 0 {
                            code_ptr += 1;
                        } else {
                            code_ptr = loop_start_code_ptr;
                        }
                    }
                    None => panic!("No loop found."),
                },
                PRINT => {
                    outputs.push(memory[ptr]);
                    code_ptr += 1;
                }
                INPUT => {
                    memory[ptr] = user_input;
                    inputs.push(user_input);
                    code_ptr += 1;
                }
                _ => code_ptr += 1,
            }

            instructions_processed += 1;
            assert!(
                instructions_processed <= MAX_INSTRUCTIONS,
                "Operations limit reached {MAX_INSTRUCTIONS}\n{memory:?}"
            );
        }
        self.update_terminal(term, &memory, code_ptr, ptr, &outputs, &inputs, true);
    }
}
