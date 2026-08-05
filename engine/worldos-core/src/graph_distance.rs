//! Khoảng cách BFS giữa các zone trên đồ thị láng giềng.
//!
//! Trước đây `apply_attractor_fields` dùng `|zone_id_i − zone_id_j|` làm "khoảng cách",
//! tức là đo trên trục đánh số ID chứ không phải trên đồ thị mà khuếch tán đang dùng.
//! Hai hình học mâu thuẫn cùng tồn tại. Module này cung cấp hình học duy nhất, đúng.

use std::collections::{HashMap, VecDeque};

use crate::types::ZoneStateSerial;

/// Ma trận khoảng cách hop giữa mọi cặp zone. Dựng lại khi topology đổi.
#[derive(Debug, Clone, Default)]
pub struct ZoneDistanceMap {
    /// zone_id -> chỉ số hàng
    index: HashMap<u32, usize>,
    /// Ma trận phẳng n×n; `u32::MAX` = không tới được.
    dist: Vec<u32>,
    n: usize,
}

impl ZoneDistanceMap {
    /// BFS đa nguồn: một lượt BFS cho mỗi zone. `O(V·(V+E))`.
    /// Với vài trăm zone (quy mô hiện tại) chi phí không đáng kể; nếu số zone vượt
    /// vài nghìn, chuyển sang tính theo yêu cầu và cache theo attractor.
    pub fn build(zones: &[ZoneStateSerial]) -> Self {
        let n = zones.len();
        let mut index = HashMap::with_capacity(n);
        for (i, z) in zones.iter().enumerate() {
            index.insert(z.id, i);
        }

        let mut dist = vec![u32::MAX; n * n];

        for (src_idx, _) in zones.iter().enumerate() {
            dist[src_idx * n + src_idx] = 0;
            let mut queue = VecDeque::new();
            queue.push_back(src_idx);

            while let Some(cur) = queue.pop_front() {
                let cur_d = dist[src_idx * n + cur];
                for &nb_id in &zones[cur].neighbors {
                    if let Some(&nb_idx) = index.get(&nb_id) {
                        if dist[src_idx * n + nb_idx] == u32::MAX {
                            dist[src_idx * n + nb_idx] = cur_d + 1;
                            queue.push_back(nb_idx);
                        }
                    }
                }
            }
        }

        Self { index, dist, n }
    }

    /// Số hop ngắn nhất giữa hai zone. `None` khi một trong hai không tồn tại
    /// hoặc chúng thuộc hai thành phần liên thông khác nhau.
    pub fn hops(&self, from_zone_id: u32, to_zone_id: u32) -> Option<u32> {
        let a = *self.index.get(&from_zone_id)?;
        let b = *self.index.get(&to_zone_id)?;
        let d = self.dist[a * self.n + b];
        if d == u32::MAX {
            None
        } else {
            Some(d)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{ZoneState, ZoneStateSerial};

    fn line_of(n: u32) -> Vec<ZoneStateSerial> {
        (0..n)
            .map(|i| {
                let mut neighbors = Vec::new();
                if i > 0 { neighbors.push(i - 1); }
                if i + 1 < n { neighbors.push(i + 1); }
                ZoneStateSerial { id: i, state: ZoneState::new(100.0), neighbors }
            })
            .collect()
    }

    #[test]
    fn test_hops_along_a_line() {
        let map = ZoneDistanceMap::build(&line_of(5));
        assert_eq!(map.hops(0, 0), Some(0));
        assert_eq!(map.hops(0, 1), Some(1));
        assert_eq!(map.hops(0, 4), Some(4));
        assert_eq!(map.hops(4, 0), Some(4), "khoảng cách phải đối xứng");
    }

    /// Điểm mấu chốt: ID xa nhau nhưng kề nhau trên đồ thị thì khoảng cách phải là 1.
    /// Công thức cũ |id_i − id_j| sẽ cho 99.
    #[test]
    fn test_far_ids_that_are_graph_neighbours_are_one_hop() {
        let zones = vec![
            ZoneStateSerial { id: 0, state: ZoneState::new(100.0), neighbors: vec![100] },
            ZoneStateSerial { id: 100, state: ZoneState::new(100.0), neighbors: vec![0] },
        ];
        let map = ZoneDistanceMap::build(&zones);
        assert_eq!(map.hops(0, 100), Some(1));
    }

    #[test]
    fn test_disconnected_component_returns_none() {
        let zones = vec![
            ZoneStateSerial { id: 0, state: ZoneState::new(100.0), neighbors: vec![1] },
            ZoneStateSerial { id: 1, state: ZoneState::new(100.0), neighbors: vec![0] },
            ZoneStateSerial { id: 9, state: ZoneState::new(100.0), neighbors: vec![] },
        ];
        let map = ZoneDistanceMap::build(&zones);
        assert_eq!(map.hops(0, 9), None);
    }

    #[test]
    fn test_unknown_zone_returns_none() {
        let map = ZoneDistanceMap::build(&line_of(3));
        assert_eq!(map.hops(0, 77), None);
        assert_eq!(map.hops(77, 0), None);
    }
}
