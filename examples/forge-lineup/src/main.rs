use std::process::ExitCode;

unsafe extern "C" {
    fn drone_tag_lineup_ready(input: *const u8, length: usize) -> i32;
}

fn classify(offsets: [u8; 3]) -> Result<bool, &'static str> {
    if offsets.iter().any(|&offset| offset > 5) {
        return Err("Use three synthetic offsets between 0 and 5.");
    }
    let input = i64::from(*offsets.iter().max().unwrap()).to_le_bytes();
    let result = unsafe { drone_tag_lineup_ready(input.as_ptr(), input.len()) };
    match result {
        0 => Ok(false),
        1 => Ok(true),
        _ => Err("The Forge export refused that input."),
    }
}

fn run() -> Result<(), &'static str> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.as_slice() == ["--self-check"] {
        for a in 0..=5 {
            for b in 0..=5 {
                for c in 0..=5 {
                    if classify([a, b, c])? != [a, b, c].iter().all(|&x| x <= 2) {
                        return Err("Forge export disagrees with the known synthetic lineup rule.");
                    }
                }
            }
        }
        println!("Synthetic lineup: 216/216 match the reference rule.");
        return Ok(());
    }
    let [a, b, c] = args.as_slice() else {
        return Err("Usage: drone-tag-forge-lineup OFFSET OFFSET OFFSET | --self-check");
    };
    let parse = |s: &str| s.parse::<u8>().map_err(|_| "Offsets must be whole numbers 0 to 5.");
    let ready = classify([parse(a)?, parse(b)?, parse(c)?])?;
    println!("{}", if ready { "READY" } else { "NOT READY" });
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => { eprintln!("{e}"); ExitCode::FAILURE }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn out_of_domain_input_is_rejected() {
        assert!(classify([1, 2, 6]).is_err());
    }
}
