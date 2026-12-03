fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Cùng file proto với worldos-grpc. Hai crate sinh client/server riêng;
    // wire format là protobuf của file này.
    tonic_prost_build::configure()
        .build_server(false)
        .build_client(true)
        .compile_protos(
            &["../engine/proto/worldos/simulation.proto"],
            &["../engine/proto"],
        )?;
    Ok(())
}
