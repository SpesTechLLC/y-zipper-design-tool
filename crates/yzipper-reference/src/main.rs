use std::path::Path;

use yzipper_reference::{Kit, Options, Plate};

fn run() -> Result<(), String> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let [source, target, rest @ ..] = args.as_slice() else {
        return Err(
            "Usage: yzipper-reference SOURCE.3mf OUTPUT.sc|OUTPUT.3mf [strips|slider] [periods]"
                .into(),
        );
    };
    let plate = match rest
        .first()
        .and_then(|arg| arg.to_str())
        .unwrap_or("strips")
    {
        "strips" => Plate::Strips,
        "slider" => Plate::Slider,
        _ => return Err("Choose strips or slider.".into()),
    };
    let periods = rest
        .get(1)
        .map(|value| {
            value
                .to_str()
                .and_then(|text| text.parse().ok())
                .ok_or("Expected an integer period count.")
        })
        .transpose()?;
    if rest.len() > 2 {
        return Err("Too many arguments.".into());
    }
    let data = std::fs::read(source).map_err(|e| format!("Read source 3MF: {e}"))?;
    let kit = Kit::generate(
        &data,
        Options {
            plate,
            periods,
            length_mm: None,
        },
    )?;
    let target = Path::new(target);
    let bytes = match target.extension().and_then(|ext| ext.to_str()) {
        Some("sc") => kit.solidcraft()?,
        Some("3mf") => kit.print_3mf()?,
        _ => return Err("Use an output extension of .sc or .3mf.".into()),
    };
    use std::io::Write;
    let mut output =
        std::fs::File::create_new(target).map_err(|e| format!("Create output: {e}"))?;
    output
        .write_all(&bytes)
        .map_err(|e| format!("Write output: {e}"))?;
    println!(
        "{}",
        serde_json::to_string_pretty(&kit.report()?).map_err(|e| e.to_string())?
    );
    Ok(())
}

fn main() {
    if let Err(reason) = run() {
        eprintln!("{reason}");
        std::process::exit(1);
    }
}
