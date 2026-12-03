//! Mt19937 của PHP 8 (`MT_RAND_MT19937`), kể cả `mt_rand($min, $max)` từ PHP 7.1:
//! một số 32 bit, rồi lấy modulo không lệch (`php_random_range32`).
//! `mt_rand()` không tham số là `generate() >> 1`.

const N: usize = 624;
const M: usize = 397;

pub struct PhpMt {
    state: [u32; N],
    count: usize,
}

impl PhpMt {
    pub fn seed(seed: u32) -> Self {
        let mut state = [0u32; N];
        state[0] = seed;
        for i in 1..N {
            let prev = state[i - 1];
            state[i] = 1_812_433_253u32
                .wrapping_mul(prev ^ (prev >> 30))
                .wrapping_add(i as u32);
        }
        let mut rng = Self { state, count: N };
        rng.reload();
        rng
    }

    pub fn mt_rand_31(&mut self) -> i64 {
        i64::from(self.generate() >> 1)
    }

    pub fn mt_rand(&mut self, min: i64, max: i64) -> i64 {
        if max <= min {
            return min;
        }
        let span = (max - min) as u32;
        min + i64::from(self.range32(span))
    }

    fn generate(&mut self) -> u32 {
        if self.count >= N {
            self.reload();
        }
        let mut s1 = self.state[self.count];
        self.count += 1;
        s1 ^= s1 >> 11;
        s1 ^= (s1 << 7) & 0x9d2c_5680;
        s1 ^= (s1 << 15) & 0xefc6_0000;
        s1 ^ (s1 >> 18)
    }

    fn range32(&mut self, mut umax: u32) -> u32 {
        let mut result = self.generate();
        if umax == u32::MAX {
            return result;
        }
        umax = umax.wrapping_add(1);
        if umax & umax.wrapping_sub(1) == 0 {
            return result & umax.wrapping_sub(1);
        }
        let limit = u32::MAX - (u32::MAX % umax) - 1;
        let mut tries = 0u32;
        while result > limit {
            tries += 1;
            if tries > 50 {
                break;
            }
            result = self.generate();
        }
        result % umax
    }

    fn reload(&mut self) {
        for i in 0..(N - M) {
            self.state[i] = twist(self.state[i + M], self.state[i], self.state[i + 1]);
        }
        for i in (N - M)..(N - 1) {
            self.state[i] = twist(self.state[i + M - N], self.state[i], self.state[i + 1]);
        }
        self.state[N - 1] = twist(self.state[M - 1], self.state[N - 1], self.state[0]);
        self.count = 0;
    }
}

fn twist(m: u32, u: u32, v: u32) -> u32 {
    let mixed = (u & 0x8000_0000) | (v & 0x7fff_ffff);
    let magic = if v & 1 == 1 { 0x9908_b0df } else { 0 };
    m ^ (mixed >> 1) ^ magic
}

/// Seed 32 bit từ seed vũ trụ, tick và salt (actor id, hoặc số âm cho một nhánh cả vũ trụ).
pub fn branch_seed(universe_seed: i64, tick: i64, salt: i64) -> u32 {
    let mut x = (universe_seed as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    x ^= (tick as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= (salt as u64).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^= x >> 33;
    x as u32
}

#[derive(Clone, Debug, PartialEq)]
pub struct BranchRolls {
    pub life_roll: i64,
    pub life_event: bool,
    pub name_roll: i64,
    pub class_roll: i64,
    pub social_class: &'static str,
    pub traits: Vec<f64>,
    pub skip_roll: i64,
    pub skip_spawn: bool,
    pub rebel_roll: i64,
    pub rebel: bool,
    pub cult_roll: i64,
    pub cult: bool,
    pub leader_roll: i64,
    pub leader: bool,
}

/// Cùng thứ tự `mt_srand` rồi các lần `mt_rand` của life event, tên, giai cấp, trait, cult/rebel.
pub fn scripted_rolls(seed: u32) -> BranchRolls {
    let mut rng = PhpMt::seed(seed);
    let life_roll = rng.mt_rand(1, 100);
    let name_roll = rng.mt_rand(100, 999);
    let class_roll = rng.mt_rand(1, 100);
    let traits = (0..18).map(|_| rng.mt_rand(0, 100) as f64 / 100.0).collect();
    let skip_roll = rng.mt_rand(0, 10);
    let rebel_roll = rng.mt_rand(0, 5);
    let cult_roll = rng.mt_rand(0, 5);
    let leader_roll = rng.mt_rand(0, 5);
    BranchRolls {
        life_event: life_roll > 90,
        life_roll,
        name_roll,
        social_class: if class_roll > 80 { "citizen" } else { "serf" },
        class_roll,
        traits,
        skip_spawn: skip_roll > 3,
        skip_roll,
        rebel: rebel_roll == 0,
        rebel_roll,
        cult: cult_roll == 0,
        cult_roll,
        leader: leader_roll == 0,
        leader_roll,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seeded_rolls_match_php_8_mt_srand_42() {
        let rolls = scripted_rolls(42);
        assert_eq!(rolls.life_roll, 43);
        assert!(!rolls.life_event);
        assert_eq!(rolls.name_roll, 267);
        assert_eq!(rolls.class_roll, 77);
        assert_eq!(rolls.social_class, "serf");
        assert!((rolls.traits[0] - 0.55).abs() < 1e-12);
        assert!((rolls.traits[3] - 0.10).abs() < 1e-12);
        assert!((rolls.traits[7] - 0.0).abs() < 1e-12);
        assert!((rolls.traits[17] - 0.05).abs() < 1e-12);
        assert_eq!(rolls.skip_roll, 8);
        assert!(rolls.skip_spawn);
        assert_eq!(rolls.rebel_roll, 1);
        assert!(!rolls.rebel);
        assert_eq!(rolls.cult_roll, 5);
        assert!(!rolls.cult);
        assert_eq!(rolls.leader_roll, 5);
        assert!(!rolls.leader);
        let mut raw = PhpMt::seed(42);
        assert_eq!(raw.mt_rand_31(), 804_318_771);
        assert_eq!(branch_seed(7, 3, 999), branch_seed(7, 3, 999));
        assert_ne!(branch_seed(7, 3, 1), branch_seed(7, 3, 2));
    }
}
