fn main() -> std::process::ExitCode {
    match pdf2alpha::run_cli() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("pdf2alpha: {e:#}");
            std::process::ExitCode::FAILURE
        }
    }
}
