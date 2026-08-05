use crate::types::{EmotionField, BehaviorContext, ActorTable};

/// Engine for the Macro Layer: Civilization Emotion Field
/// Handles diffusion and decay of emotions across zones.
pub struct EmotionFieldEngine {
    pub decay_rate: f32, // Rate at which emotions return to 0 (e.g. 0.05)
}

impl EmotionFieldEngine {
    pub fn new(decay_rate: f32) -> Self {
        Self { decay_rate }
    }

    /// Update the emotion fields in the context
    pub fn update(&self, context: &mut BehaviorContext, _table: &ActorTable) {
        // 1. Apply decay to all zone emotions
        for field in &mut context.emotion_fields {
            field.fear = (field.fear - self.decay_rate).max(0.0);
            field.anger = (field.anger - self.decay_rate).max(0.0);
            field.hope = (field.hope - self.decay_rate).max(0.0);
            field.trust = (field.trust - self.decay_rate).max(0.0);
        }

        // 2. Placeholder: Diffusion 
        // In a real grid, emotions would leak to adjacent zones.
        // For now, we simulate events adding to emotions in higher layers.
    }

    /// Add an emotional impulse to a specific zone (e.g. from an event)
    pub fn add_impulse(&self, context: &mut BehaviorContext, zone_id: usize, impulse: EmotionField) {
        if let Some(field) = context.emotion_fields.get_mut(zone_id) {
            field.fear = (field.fear + impulse.fear).min(1.0);
            field.anger = (field.anger + impulse.anger).min(1.0);
            field.hope = (field.hope + impulse.hope).min(1.0);
            field.trust = (field.trust + impulse.trust).min(1.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn field(fear: f32, anger: f32, hope: f32, trust: f32) -> EmotionField {
        EmotionField { fear, anger, hope, trust }
    }

    fn context_with(fields: Vec<EmotionField>) -> BehaviorContext {
        BehaviorContext { emotion_fields: fields, ..Default::default() }
    }

    #[test]
    fn test_emotion_decay() {
        let mut context = context_with(vec![field(0.5, 0.0, 0.0, 0.0)]);
        let engine = EmotionFieldEngine::new(0.1);

        engine.update(&mut context, &ActorTable::default());

        assert!((context.emotion_fields[0].fear - 0.4).abs() < 1e-6);
    }

    #[test]
    fn test_all_emotions_decay() {
        let mut context = context_with(vec![field(0.5, 0.4, 0.6, 0.8)]);
        let engine = EmotionFieldEngine::new(0.1);

        engine.update(&mut context, &ActorTable::default());

        let f = &context.emotion_fields[0];
        assert!((f.fear - 0.4).abs() < 1e-6, "fear should decay");
        assert!((f.anger - 0.3).abs() < 1e-6, "anger should decay");
        assert!((f.hope - 0.5).abs() < 1e-6, "hope should decay");
        assert!((f.trust - 0.7).abs() < 1e-6, "trust should decay");
    }

    #[test]
    fn test_multiple_fields_decay_independently() {
        let mut context = context_with(vec![
            field(0.9, 0.1, 0.5, 0.1),
            field(0.2, 0.9, 0.8, 0.9),
        ]);
        let engine = EmotionFieldEngine::new(0.2);

        engine.update(&mut context, &ActorTable::default());

        assert!((context.emotion_fields[0].fear - 0.7).abs() < 1e-6, "field 0 fear decay");
        assert!((context.emotion_fields[1].trust - 0.7).abs() < 1e-6, "field 1 trust decay");
    }

    #[test]
    fn test_decay_never_goes_below_zero() {
        let mut context = context_with(vec![field(0.05, 0.0, 0.0, 0.0)]);
        let engine = EmotionFieldEngine::new(0.2);

        engine.update(&mut context, &ActorTable::default());

        let f = &context.emotion_fields[0];
        assert!(f.fear >= 0.0, "fear should not go negative");
        assert!(f.anger >= 0.0, "anger should not go negative");
        assert!(f.hope >= 0.0, "hope should not go negative");
        assert!(f.trust >= 0.0, "trust should not go negative");
    }

    #[test]
    fn test_impulse_adds_to_field() {
        let mut context = context_with(vec![field(0.3, 0.3, 0.3, 0.3)]);
        let engine = EmotionFieldEngine::new(0.0); // không phân rã tự nhiên

        engine.add_impulse(&mut context, 0, field(0.5, 0.0, 0.0, 0.2));

        // fear = min(0.3 + 0.5, 1.0) = 0.8; trust = min(0.3 + 0.2, 1.0) = 0.5.
        let f = &context.emotion_fields[0];
        assert!((f.fear - 0.8).abs() < 1e-6, "fear should increase from impulse, got {}", f.fear);
        assert!((f.trust - 0.5).abs() < 1e-6, "trust should increase from impulse, got {}", f.trust);
    }

    #[test]
    fn test_impulse_is_clamped_to_one() {
        let mut context = context_with(vec![field(0.9, 0.0, 0.0, 0.0)]);
        let engine = EmotionFieldEngine::new(0.0);

        engine.add_impulse(&mut context, 0, field(0.5, 0.0, 0.0, 0.0));

        // fear = min(0.9 + 0.5, 1.0) = 1.0 exactly.
        assert!(
            (context.emotion_fields[0].fear - 1.0).abs() < 1e-6,
            "impulse must clamp at 1.0, got {}",
            context.emotion_fields[0].fear
        );
    }

    #[test]
    fn test_impulse_on_unknown_zone_is_ignored() {
        let mut context = context_with(vec![field(0.3, 0.0, 0.0, 0.0)]);
        let engine = EmotionFieldEngine::new(0.0);

        engine.add_impulse(&mut context, 99, field(1.0, 0.0, 0.0, 0.0));

        assert!((context.emotion_fields[0].fear - 0.3).abs() < 1e-6, "zone khác không bị ảnh hưởng");
    }

    #[test]
    fn test_default_field_is_zeroed() {
        let f = EmotionField::default();
        assert_eq!(f.fear, 0.0);
        assert_eq!(f.anger, 0.0);
        assert_eq!(f.hope, 0.0);
        assert_eq!(f.trust, 0.0);
    }
}
