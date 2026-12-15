use handsfree_brain::{plan_action, ModelConfig};
use handsfree_driver_windows::WindowsDriver;
use handsfree_protocol::{
    dispatch, DriverError, DriverPayload, DriverRequest, DriverResponse, MockDriver,
};
use std::io::{self, BufRead, Write};
use std::process::ExitCode;

enum DriverChoice {
    Mock(MockDriver),
    Windows(WindowsDriver),
}

impl DriverChoice {
    fn from_name(name: &str) -> Result<Self, String> {
        match name {
            "mock" => Ok(Self::Mock(MockDriver::new())),
            "windows" => Ok(Self::Windows(WindowsDriver::new())),
            "auto" => {
                if cfg!(target_os = "windows") {
                    Ok(Self::Windows(WindowsDriver::new()))
                } else {
                    Ok(Self::Mock(MockDriver::new()))
                }
            }
            other => Err(format!(
                "unknown driver '{other}' (expected: auto, mock, windows)"
            )),
        }
    }

    fn handle(&mut self, req: DriverRequest) -> DriverResponse {
        match self {
            Self::Mock(d) => dispatch(d, req),
            Self::Windows(d) => dispatch(d, req),
        }
    }
}

fn print_usage() {
    eprintln!(
        "handsfree-driver — Windows community CLI & JSON-over-stdio runner (Apache-2.0)

Usage:
  handsfree-driver [--driver auto|mock|windows] --capabilities
  handsfree-driver [--driver auto|mock|windows] --read-screen
  handsfree-driver [--driver auto|mock|windows] --run \"Click Compose\"
  handsfree-driver [--driver auto|mock|windows] --serve"
    );
}

fn emit(resp: &DriverResponse) -> io::Result<()> {
    let mut out = io::stdout().lock();
    serde_json::to_writer(&mut out, resp).map_err(io::Error::other)?;
    out.write_all(b"\n")?;
    out.flush()
}

fn serve(driver: &mut DriverChoice) -> io::Result<()> {
    let stdin = io::stdin();
    for line in stdin.lock().lines() {
        let raw = line?;
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        let resp = match serde_json::from_str::<DriverRequest>(trimmed) {
            Ok(req) => driver.handle(req),
            Err(err) => DriverResponse::err(DriverError::invalid(format!(
                "invalid JSON request: {err}"
            ))),
        };
        emit(&resp)?;
    }
    Ok(())
}

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let mut driver_name = String::from("auto");
    let mut mode: Option<String> = None;
    let mut run_phrase: Option<String> = None;

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--driver" => match args.next() {
                Some(v) => driver_name = v,
                None => {
                    eprintln!("--driver requires a value");
                    return ExitCode::from(2);
                }
            },
            "--run" => match args.next() {
                Some(v) => {
                    mode = Some("--run".to_string());
                    run_phrase = Some(v);
                }
                None => {
                    eprintln!("--run requires a command phrase");
                    return ExitCode::from(2);
                }
            },
            "--capabilities" | "--read-screen" | "--serve" => mode = Some(arg),
            "-h" | "--help" => {
                print_usage();
                return ExitCode::SUCCESS;
            }
            other => {
                eprintln!("unknown argument: {other}");
                print_usage();
                return ExitCode::from(2);
            }
        }
    }

    let mut driver = match DriverChoice::from_name(&driver_name) {
        Ok(d) => d,
        Err(msg) => {
            eprintln!("{msg}");
            return ExitCode::from(2);
        }
    };

    let result = match mode.as_deref() {
        Some("--capabilities") => emit(&driver.handle(DriverRequest::Capabilities)),
        Some("--read-screen") => emit(&driver.handle(DriverRequest::ReadScreen)),
        Some("--serve") => serve(&mut driver),
        Some("--run") => {
            let phrase = run_phrase.unwrap_or_default();
            match driver.handle(DriverRequest::ReadScreen) {
                DriverResponse::Ok {
                    result: DriverPayload::Screen(snap),
                    ..
                } => match plan_action(&phrase, &snap, None, &ModelConfig::default()) {
                    Ok((req, _)) => emit(&driver.handle(req)),
                    Err(e) => emit(&DriverResponse::err(DriverError::invalid(e.0))),
                },
                other => emit(&other),
            }
        }
        _ => {
            print_usage();
            return ExitCode::from(2);
        }
    };

    if let Err(err) = result {
        eprintln!("io error: {err}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
