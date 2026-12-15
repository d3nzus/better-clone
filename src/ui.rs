// prompts, colors, progress
use std::io::{self, Write};

use crate::plan::Plan;

pub fn confirm_plan(plan: &Plan) -> Result<bool, String> {
    print!("{}", plan.generate_preview());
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
