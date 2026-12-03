//! Adapter JSON cho phase ý kiến. Toán nằm ở `worldos-core::opinion`.

use worldos_core::opinion::{degroot_step, hegselmann_krause_step, independent_cascade, parse_model, polarization, OpinionModel, SocialEdge};

use crate::RunSocialPhaseRequest;

pub fn run(request: &RunSocialPhaseRequest) -> Result<String, String> {
    let model = parse_model(&request.model).ok_or_else(|| format!("unknown model {}", request.model))?;
    let graph: serde_json::Value = serde_json::from_str(&request.graph_json).map_err(|err| err.to_string())?;
    let actors = graph.get("actors").and_then(|value| value.as_array()).cloned().unwrap_or_default();
    let mut ids = Vec::new();
    let mut values = Vec::new();
    for actor in &actors {
        let id = actor.get("id").and_then(|value| value.as_u64()).ok_or("actor id")?;
        let value = actor.get("value").and_then(|item| item.as_f64()).unwrap_or(0.5);
        ids.push(id);
        values.push(value.clamp(0.0, 1.0));
    }
    let edges = graph
        .get("edges")
        .and_then(|value| value.as_array())
        .into_iter()
        .flatten()
        .filter_map(|edge| {
            Some(SocialEdge {
                source: edge.get("source")?.as_u64()?,
                target: edge.get("target")?.as_u64()?,
                weight: edge.get("weight").and_then(|value| value.as_f64()).unwrap_or(1.0),
            })
        })
        .collect::<Vec<_>>();
    let seeds = graph
        .get("seeds")
        .and_then(|value| value.as_array())
        .map(|items| items.iter().filter_map(|item| item.as_u64()).collect::<Vec<_>>())
        .unwrap_or_default();
    let index = |id: u64| ids.iter().position(|item| *item == id);
    let (next, activated) = match model {
        OpinionModel::DeGroot => (degroot_step(&values, &edges, index), Vec::new()),
        OpinionModel::HegselmannKrause => (hegselmann_krause_step(&values, request.epsilon), Vec::new()),
        OpinionModel::IndependentCascade => {
            let activated = independent_cascade(&ids, &seeds, &edges, request.probability, request.seed, request.tick);
            let mut updated = values.clone();
            for id in &activated {
                if let Some(pos) = index(*id) {
                    updated[pos] = 1.0;
                }
            }
            for id in &seeds {
                if let Some(pos) = index(*id) {
                    updated[pos] = 1.0;
                }
            }
            (updated, activated)
        }
    };
    let body = serde_json::json!({
        "universe_id": request.universe_id,
        "topic": request.topic,
        "model": request.model,
        "opinions": ids.iter().zip(next.iter()).map(|(id, value)| serde_json::json!({"id": id, "value": value})).collect::<Vec<_>>(),
        "polarization": polarization(&next),
        "activated": activated,
    });
    Ok(body.to_string())
}
