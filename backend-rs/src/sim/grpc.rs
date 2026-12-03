//! Client Tonic sinh từ `engine/proto/worldos/simulation.proto`.
//! `worldos-grpc` sinh server từ cùng file; crate này chỉ sinh client.

pub mod proto {
    tonic::include_proto!("worldos.simulation");
}

use proto::simulation_engine_client::SimulationEngineClient;
use proto::{AdvanceRequest, AdvanceResponse, EvaluateRulesRequest, EvaluateRulesResponse, RunSocialPhaseRequest, RunSocialPhaseResponse};
use tonic::transport::Channel;

pub fn engine_grpc_url() -> String {
    std::env::var("ENGINE_GRPC_URL").unwrap_or_else(|_| "http://engine:50051".to_string())
}

pub async fn advance(request: AdvanceRequest) -> Result<AdvanceResponse, String> {
    let url = engine_grpc_url();
    let channel = Channel::from_shared(url.clone())
        .map_err(|err| err.to_string())?
        .connect()
        .await
        .map_err(|err| format!("engine gRPC {url}: {err}"))?;
    let mut client = SimulationEngineClient::new(channel);
    let response = client
        .advance(request)
        .await
        .map_err(|err| format!("Advance rpc: {err}"))?;
    Ok(response.into_inner())
}

pub async fn evaluate_rules(request: EvaluateRulesRequest) -> Result<EvaluateRulesResponse, String> {
    let url = engine_grpc_url();
    let channel = Channel::from_shared(url.clone())
        .map_err(|err| err.to_string())?
        .connect()
        .await
        .map_err(|err| format!("engine gRPC {url}: {err}"))?;
    let mut client = SimulationEngineClient::new(channel);
    let response = client
        .evaluate_rules(request)
        .await
        .map_err(|err| format!("EvaluateRules rpc: {err}"))?;
    Ok(response.into_inner())
}

pub async fn run_social_phase(request: RunSocialPhaseRequest) -> Result<RunSocialPhaseResponse, String> {
    let url = engine_grpc_url();
    let channel = Channel::from_shared(url.clone())
        .map_err(|err| err.to_string())?
        .connect()
        .await
        .map_err(|err| format!("engine gRPC {url}: {err}"))?;
    let mut client = SimulationEngineClient::new(channel);
    let response = client
        .run_social_phase(request)
        .await
        .map_err(|err| format!("RunSocialPhase rpc: {err}"))?;
    Ok(response.into_inner())
}
