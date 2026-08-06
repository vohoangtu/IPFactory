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
    ///
    /// P1: decay là phép NHÂN (`x * (1 - r)`), không phải phép trừ (`x - r`).
    /// Với phép trừ, `x(t+1) = max(0, x - r) + impulse` không có điểm cân bằng trong:
    /// impulse nhỏ hơn r thì trường về 0, lớn hơn r thì bò lên bão hoà ở 1 — trường
    /// cảm xúc chỉ có thể mang hai giá trị. Phép nhân cho hồi phục mũ về
    /// `impulse / r`, một cân bằng phụ thuộc trạng thái zone.
    pub fn update(&self, context: &mut BehaviorContext, _table: &ActorTable) {
        // 1. Apply decay to all zone emotions
        let keep = (1.0 - self.decay_rate).max(0.0);
        for field in &mut context.emotion_fields {
            field.fear = (field.fear * keep).max(0.0);
            field.anger = (field.anger * keep).max(0.0);
            field.hope = (field.hope * keep).max(0.0);
            field.trust = (field.trust * keep).max(0.0);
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

        // decay nhân: 0.5 * (1 - 0.1) = 0.45 (trước P1 là phép trừ, cho 0.4)
        assert!((context.emotion_fields[0].fear - 0.45).abs() < 1e-6);
    }

    #[test]
    fn test_all_emotions_decay() {
        let mut context = context_with(vec![field(0.5, 0.4, 0.6, 0.8)]);
        let engine = EmotionFieldEngine::new(0.1);

        engine.update(&mut context, &ActorTable::default());

        let f = &context.emotion_fields[0];
        // decay nhân: x * (1 - 0.1)
        assert!((f.fear - 0.45).abs() < 1e-6, "fear should decay");
        assert!((f.anger - 0.36).abs() < 1e-6, "anger should decay");
        assert!((f.hope - 0.54).abs() < 1e-6, "hope should decay");
        assert!((f.trust - 0.72).abs() < 1e-6, "trust should decay");
    }

    #[test]
    fn test_multiple_fields_decay_independently() {
        let mut context = context_with(vec![
            field(0.9, 0.1, 0.5, 0.1),
            field(0.2, 0.9, 0.8, 0.9),
        ]);
        let engine = EmotionFieldEngine::new(0.2);

        engine.update(&mut context, &ActorTable::default());

        // decay nhân: 0.9 * (1 - 0.2) = 0.72 (trước P1 là phép trừ, cho 0.7)
        assert!((context.emotion_fields[0].fear - 0.72).abs() < 1e-6, "field 0 fear decay");
        assert!((context.emotion_fields[1].trust - 0.72).abs() < 1e-6, "field 1 trust decay");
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
