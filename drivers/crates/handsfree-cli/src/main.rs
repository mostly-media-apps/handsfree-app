use handsfree_driver_linux::LinuxDriver;
use handsfree_driver_windows::WindowsDriver;
use handsfree_protocol::{dispatch, DriverError, DriverRequest, DriverResponse, MockDriver};
use std::io::{self, BufRead, Write};
use std::process::ExitCode;

enum DriverChoice {
    Mock(MockDriver),
    Linux(LinuxDriver),
    Windows(WindowsDriver),
}

impl DriverChoice {
    fn from_name(name: &str) -> Result<Self, String> {
        match name {
            "mock" => Ok(Self::Mock(MockDriver::new())),
            "linux" => Ok(Self::Linux(LinuxDriver::new())),
            "windows" => Ok(Self::Windows(WindowsDriver::new())),
            "auto" => {
                if cfg!(target_os = "linux") {
                    Ok(Self::Linux(LinuxDriver::new()))
                } else if cfg!(target_os = "windows") {
                    Ok(Self::Windows(WindowsDriver::new()))
                } else {
                    Ok(Self::Mock(MockDriver::new()))
                }
            }
            other => Err(format!(
                "unknown driver '{other}' (expected: auto, mock, linux, windows)"
            )),
        }
    }

    fn handle(&mut self, req: DriverRequest) -> DriverResponse {
        match self {
            Self::Mock(d) => dispatch(d, req),
            Self::Linux(d) => dispatch(d, req),
            Self::Windows(d) => dispatch(d, req),
        }
    }
}

fn print_usage() {
    eprintln!(
        "handsfree-driver — open JSON-over-stdio driver runner (Apache-2.0)

Usage:
  handsfree-driver [--driver auto|mock|linux|windows] --capabilities
  handsfree-driver [--driver auto|mock|linux|windows] --read-screen
  handsfree-driver [--driver auto|mock|linux|windows] --serve"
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

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--driver" => match args.next() {
                Some(v) => driver_name = v,
                None => {
                    eprintln!("--driver requires a value");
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
