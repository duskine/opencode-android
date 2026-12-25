use alacritty_terminal::term::{Config as TermConfig, Term};
use alacritty_terminal::vte::ansi::Processor;
use std::process::Command;

#[derive(Debug, Clone)]
pub struct TerminalOutput { pub stdout: String, pub stderr: String, pub exit_code: i32 }

pub struct Terminal {
    pub term: Term<alacritty_terminal::event::VoidListener>,
    pub processor: Processor,
}

impl Terminal {
    pub fn new(cols: usize, rows: usize) -> Self {
        let config = TermConfig::default();
        struct D { cols: usize, rows: usize }
        impl alacritty_terminal::grid::Dimensions for D {
            fn total_lines(&self) -> usize { self.rows }
            fn screen_lines(&self) -> usize { self.rows }
            fn columns(&self) -> usize { self.cols }
        }
        let d = D { cols, rows };
        let term = Term::new(config, &d, alacritty_terminal::event::VoidListener);
        Self { term, processor: Processor::new() }
    }

    pub fn feed(&mut self, bytes: &[u8]) {
        self.processor.advance(&mut self.term, bytes);
    }

    pub fn run(shell: &str, cmd: &str) -> Result<TerminalOutput, String> {
        let out = Command::new(shell).arg("-c").arg(cmd).output().map_err(|e| e.to_string())?;
        Ok(TerminalOutput {
            stdout: String::from_utf8_lossy(&out.stdout).to_string(),
            stderr: String::from_utf8_lossy(&out.stderr).to_string(),
            exit_code: out.status.code().unwrap_or(-1),
        })
    }
}