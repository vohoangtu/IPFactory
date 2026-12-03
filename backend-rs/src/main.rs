use std::process::ExitCode;

fn main() -> ExitCode {
    // Không gọi migrate. Schema thuộc về các migration PHP đã áp lên Postgres.
    app::configure().run()
}
