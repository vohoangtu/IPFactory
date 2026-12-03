use std::process::ExitCode;

fn main() -> ExitCode {
    if let Err(message) = app::secrets::check() {
        eprintln!("worldos-orchestrator: {message}");
        return ExitCode::from(78);
    }
    // Không gọi migrate. Schema thuộc về các migration PHP đã áp lên Postgres.
    app::configure().run()
}
