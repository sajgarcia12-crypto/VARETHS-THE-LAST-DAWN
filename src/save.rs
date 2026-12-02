#[derive(Clone, Copy, Debug)]
pub struct SlotSave {
    pub player_x: f32,
    pub player_y: f32,
    pub intro_seen: bool,
}

impl SlotSave {
    pub fn fresh() -> Self {
        Self {
            player_x: 150.0,
            player_y: 360.0,
            intro_seen: true,
        }
    }
}

fn key(slot: usize) -> String {
    format!("vareths_slot_{}", slot + 1)
}

pub async fn load_slot(slot: usize) -> Option<SlotSave> {
    let storage = quad_storage::STORAGE.lock().ok()?;
    let text = storage.get(&key(slot))?;
    let mut values = text.split(',');
    let player_x = values.next()?.parse::<f32>().ok()?;
    let player_y = values.next()?.parse::<f32>().ok()?;
    let intro_seen = values.next()? == "1";
    if !player_x.is_finite() || !player_y.is_finite() {
        return None;
    }
    Some(SlotSave { player_x, player_y, intro_seen })
}

pub async fn save_slot(slot: usize, data: SlotSave) -> bool {
    let encoded = format!("{:.2},{:.2},{}", data.player_x, data.player_y,
        if data.intro_seen { 1 } else { 0 });
    let Ok(mut storage) = quad_storage::STORAGE.lock() else {
        return false;
    };
    storage.set(&key(slot), &encoded);
    true
}
