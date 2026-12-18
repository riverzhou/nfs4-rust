//! Retail 4.50 `sub_43ADC0` camera-slot road-node lookup.
//!
//! Slot arrays: primary `dword_661950[slot]`, override `dword_661958[slot]`.
//! An override wins for reading `kind`; kind 19 redirects through
//! `dword_660DF0[2 * *(obj+368) + slot]`. The final object returns its signed
//! `+200` value when non-negative, otherwise its copied `+120` road node.
//! Pairfinal slot 0: primary kind 2, no override, copied road_node 1065 and
//! override -1 -> 1065 (equal to racer0.road_node).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CameraNodeFields {
    pub kind: u32,
    pub road_node: u32,
    pub road_node_override: i32,
    pub kind19_index: u32,
}

/// `sub_43ADC0` with the kind-19 table lookup supplied as `kind19_resolved`
/// (because the C function indexes a 64-entry pointer table; passing the
/// already-resolved object keeps this helper independent of raw pointers).
pub fn camera_road_node(
    primary: Option<CameraNodeFields>,
    override_slot: Option<CameraNodeFields>,
    kind19_resolved: Option<CameraNodeFields>,
) -> Option<u32> {
    let active = override_slot.or(primary);
    let kind = active.map(|c| c.kind).unwrap_or(0);
    let chosen = if kind == 19 {
        kind19_resolved
    } else {
        override_slot.or(primary)
    }?;
    if chosen.road_node_override < 0 {
        Some(chosen.road_node)
    } else {
        Some(chosen.road_node_override as u32)
    }
}

/// Resolve a kind-19 object's `kind19_index` to the camera-table pointer
/// index `2 * index + slot`, matching `dword_660DF0[2 * *(v5+368) + slot]`.
pub fn kind19_table_index(kind19_index: u32, slot: usize) -> Option<usize> {
    let index = (2u32).checked_mul(kind19_index)?.checked_add(slot as u32)?;
    (index < 64).then_some(index as usize)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pairfinal_primary_kind2_returns_copied_road_node_1065() {
        let primary = CameraNodeFields {
            kind: 2,
            road_node: 1065,
            road_node_override: -1,
            kind19_index: 0,
        };
        assert_eq!(camera_road_node(Some(primary), None, None), Some(1065));
    }

    #[test]
    fn override_wins_kind_and_node() {
        let primary = CameraNodeFields {
            kind: 2,
            road_node: 1065,
            road_node_override: -1,
            kind19_index: 0,
        };
        let over = CameraNodeFields {
            kind: 0,
            road_node: 55,
            road_node_override: -1,
            kind19_index: 0,
        };
        assert_eq!(camera_road_node(Some(primary), Some(over), None), Some(55));
    }

    #[test]
    fn nonnegative_node_override_wins_over_copied_node() {
        let primary = CameraNodeFields {
            kind: 2,
            road_node: 1065,
            road_node_override: 4321,
            kind19_index: 0,
        };
        assert_eq!(camera_road_node(Some(primary), None, None), Some(4321));
    }

    #[test]
    fn kind19_uses_resolved_table_object() {
        let primary = CameraNodeFields {
            kind: 19,
            road_node: 100,
            road_node_override: -1,
            kind19_index: 3,
        };
        let resolved = CameraNodeFields {
            kind: 2,
            road_node: 777,
            road_node_override: -1,
            kind19_index: 0,
        };
        assert_eq!(
            camera_road_node(Some(primary), None, Some(resolved)),
            Some(777)
        );
        assert_eq!(kind19_table_index(3, 1), Some(7));
        assert_eq!(kind19_table_index(31, 1), Some(63));
        assert_eq!(kind19_table_index(32, 0), None);
    }
}
