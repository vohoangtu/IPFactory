use std::process::ExitCode;

mod observe;

fn main() -> ExitCode {
    observe::init("worldos-orchestrator");
    if let Err(message) = app::secrets::check() {
        eprintln!("worldos-orchestrator: {message}");
        return ExitCode::from(78);
    }
    // Không gọi migrate. Schema thuộc về các migration PHP đã áp lên Postgres.
    app::configure().run()
}
