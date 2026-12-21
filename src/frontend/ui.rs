// prompts, colors, progress
use std::io::{self, IsTerminal, Write};
use std::time::Duration;

use anstyle::{Color, RgbColor, Style};
use indicatif::{ProgressBar, ProgressStyle};

use crate::core::plan::Plan;

const ACCENT: Style = Style::new().fg_color(Some(Color::Rgb(RgbColor(0xe8, 0xa3, 0x3d))));
const MUTED: Style = Style::new().fg_color(Some(Color::Rgb(RgbColor(0x8b, 0x94, 0x9e))));
const NOTE: Style = MUTED.italic();
const HEADING: Style = Style::new().bold();
const NOTE_LABEL: &str = "Note from blueprint author:";

pub fn print_status(message: &str) {
    let mut out = anstream::stdout().lock();
    let _ = writeln!(
        out,
        "{}✓{} {}{}{}",
        ACCENT.render(),
        ACCENT.render_reset(),
        MUTED.render(),
        message,
        MUTED.render_reset()
    );
}

pub fn print_warning(message: &str) {
    let mut out = anstream::stdout().lock();
    let _ = writeln!(
        out,
        "{}!{} {}{}{}",
        ACCENT.render(),
        ACCENT.render_reset(),
        MUTED.render(),
        message,
        MUTED.render_reset()
    );
}

fn colors_enabled() -> bool {
    std::env::var_os("NO_COLOR").is_none_or(|value| value.is_empty())
        && std::env::var("TERM").map_or(true, |term| term != "dumb")
}

fn animation_enabled() -> bool {
    io::stderr().is_terminal() && std::env::var("TERM").map_or(true, |term| term != "dumb")
}

fn make_spinner(message: &str) -> Option<ProgressBar> {
    if !animation_enabled() {
        return None;
    }

    let template = if colors_enabled() {
        "{spinner:.yellow} {msg}"
    } else {
        "{spinner} {msg}"
    };
    let style = ProgressStyle::with_template(template)
        .ok()?
        .tick_strings(&["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"]);
    let spinner = ProgressBar::new_spinner();
    spinner.set_style(style);
    spinner.set_message(if colors_enabled() {
        format!("{}{}{}", MUTED.render(), message, MUTED.render_reset())
    } else {
        message.to_string()
    });
    spinner.enable_steady_tick(Duration::from_millis(80));
    Some(spinner)
}

pub struct Status {
    message: String,
    spinner: Option<ProgressBar>,
    printed: bool,
    print_on_finish: bool,
}

pub fn start_status(message: &str) -> Status {
    match make_spinner(message) {
        Some(spinner) => Status {
            message: message.to_string(),
            spinner: Some(spinner),
            printed: false,
            print_on_finish: true,
        },
        None => {
            print_status(message);
            Status {
                message: message.to_string(),
                spinner: None,
                printed: true,
                print_on_finish: true,
            }
        }
    }
}

pub fn start_activity(message: &str) -> Status {
    Status {
        message: message.to_string(),
        spinner: make_spinner(message),
        printed: true,
        print_on_finish: false,
    }
}

impl Status {
    pub fn finish(mut self) {
        if let Some(spinner) = self.spinner.take() {
            spinner.finish_and_clear();
        }
        if self.print_on_finish && !self.printed {
            print_status(&self.message);
        }
        self.printed = true;
    }

    pub fn finish_with(mut self, message: &str) {
        if let Some(spinner) = self.spinner.take() {
            spinner.finish_and_clear();
        }
        print_status(message);
        self.printed = true;
    }

    pub fn clear(mut self) {
        if let Some(spinner) = self.spinner.take() {
            spinner.finish_and_clear();
        }
        self.printed = true;
    }
}

impl Drop for Status {
    fn drop(&mut self) {
        if let Some(spinner) = self.spinner.take() {
            spinner.finish_and_clear();
        }
    }
}

fn write_note_text(out: &mut impl Write, message: &str) {
    for line in message.lines() {
        let _ = writeln!(out, "{}{line}{}", NOTE.render(), NOTE.render_reset());
    }
}

fn write_meta_note(out: &mut impl Write, message: &str) {
    let _ = writeln!(out, "{}{NOTE_LABEL}{}", NOTE.render(), NOTE.render_reset());
    write_note_text(out, message);
}

pub fn print_meta_note(message: &str) {
    let mut out = anstream::stdout().lock();
    write_meta_note(&mut out, message);
}

pub fn print_plan_preview(plan: &Plan) {
    let mut out = anstream::stdout().lock();
    let _ = writeln!(out);
    if let Some(description) = &plan.meta.description {
        write_note_text(&mut out, description);
        let _ = writeln!(out);
    }
    if let Some(before_msg) = &plan.meta.before_msg {
        write_meta_note(&mut out, before_msg);
        let _ = writeln!(out);
    }
    let _ = writeln!(
        out,
        "{}better-clone will:{}",
        HEADING.render(),
        HEADING.render_reset()
    );

    let mut step_number = 0;
    for step in &plan.steps {
        let Some(description) = plan.describe_step(step) else {
            continue;
        };
        step_number += 1;
        let _ = writeln!(
            out,
            "  {}{}.{} {}",
            ACCENT.render(),
            step_number,
            ACCENT.render_reset(),
            description
        );
    }

    if step_number == 1 {
        let _ = writeln!(out);
        let _ = writeln!(
            out,
            "{}Nothing else will run.{}",
            MUTED.render(),
            MUTED.render_reset()
        );
    }
}

pub fn confirm_plan(plan: &Plan) -> Result<bool, String> {
    print_plan_preview(plan);
    println!();
    print!("Continue? [y/N] ");
    io::stdout()
        .flush()
        .map_err(|err| format!("failed to flush stdout: {err}"))?;

    let mut answer = String::new();
    io::stdin()
        .read_line(&mut answer)
        .map_err(|err| format!("failed to read input: {err}"))?;

    let answer = answer.trim();
    Ok(answer.eq_ignore_ascii_case("y") || answer.eq_ignore_ascii_case("yes"))
}
