pub mod fetcher;
pub mod server;

extern crate serde;
use serde::{Deserialize, Serialize};

extern crate kreblox;
use kreblox::data_model::{camera::ScreenCoords, RblxVector3};

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct PlayerInfo {
    pub name: String,
    pub plr_addr: u32,
    pub position: RblxVector3,
    pub center: Option<ScreenCoords>,
    pub polygon: Option<Vec<ScreenCoords>>,
}

impl std::fmt::Display for PlayerInfo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            r#"Player "{}" [{:#08X}] at position {:?} ({})"#,
            self.name,
            self.plr_addr,
            self.position,
            self.center
                .map(|coords| coords.to_string())
                .unwrap_or(String::from("not on screen"))
        )
    }
}

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct ESPPayload {
    pub local_player: PlayerInfo,
    pub other_players: Vec<PlayerInfo>,
}
