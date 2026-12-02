use macroquad::file::{load_file, save_file};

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

fn path(slot: usize) -> String {
    format!("vareths_slot_{}.sav", slot + 1)
}

pub async fn load_slot(slot: usize) -> Option<SlotSave> {
    let bytes = load_file(&path(slot)).await.ok()?;
    let text = String::from_utf8(bytes).ok()?;
    let mut values = text.trim().split(',');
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
    save_file(&path(slot), encoded.as_bytes()).await.is_ok()
}
