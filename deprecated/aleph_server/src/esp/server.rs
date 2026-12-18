extern crate reqwest;
extern crate serde_json;

use std::sync::{Arc, RwLock};

use reqwest::blocking::Client;

use libkrebs::mem::weak_foreign::ForeignPtr;

use data_model::*;
use kreblox::data_model;
use kreblox::Rblx;

use super::fetcher;
use super::*;

const CLIENT_URL: &str = "http://localhost:6969";
const LOOP_TIME_MS: u64 = 20;

fn send_payload(http_client: &Client, r_payload: Result<ESPPayload, String>) {
    let request = http_client
        .post(CLIENT_URL)
        .header(reqwest::header::CONTENT_TYPE, "application/json");

    let json_payload = match r_payload {
        Ok(payload) => serde_json::to_string(&payload).unwrap(),
        Err(err_msg) => {
            eprintln!("Error getting payload: {}", err_msg);

            let mut err_json = std::collections::HashMap::new();
            err_json.insert("error", err_msg);
            serde_json::to_string(&err_json).unwrap()
        }
    };

    match request.body(json_payload).send() {
        Ok(_response) => (), //println!("Response {}", response.status().as_u16()),
        Err(err) => eprintln!("Error: {}", err),
    };
}

pub fn payload_loop(
    client: &Client,
    players: &Players,
    workspace: &Instance,
) -> Result<(), String> {
    let camera = Camera::from_instance(
        workspace
            .find_first_child_of_class("Camera")?
            .ok_or("Camera Not Found")?,
    );
    let player_list = players.get_players()?;
    let local_player = players.get_value()?.local_plr_addr;

    for _i in 1..10 {
        let payload = fetcher::get_payload(&player_list, local_player, &camera);

        send_payload(client, payload);
        std::thread::sleep(std::time::Duration::from_millis(LOOP_TIME_MS));
    }

    Ok(())
}

pub fn serve_loop(rblx_arc: Arc<RwLock<Rblx>>) -> ! {
    let client = Client::new();

    let (_data_model, workspace, players) = {
        let rblx = rblx_arc.read().unwrap();

        let data_model = rblx.get_data_model().expect("DataModel Not Found");
        let workspace = data_model
            .get_service("Workspace")
            .expect("Workspace Not Found");
        let players = Players::from_instance(
            data_model
                .get_service("Players")
                .expect("Players Not Found"),
        );

        (data_model, workspace, players)
    };

    loop {
        // remember to let go of the read lock
        // so you can refresh
        {
            for _i in 1..10 {
                match payload_loop(&client, &players, &workspace) {
                    Ok(_) => (),
                    Err(msg) => eprintln!("Error in payload loop: {}", msg),
                }
            }
        }

        // pray nobody else is holding it
        {
            match rblx_arc.write().unwrap().refresh() {
                Ok(_) => (),
                Err(err_msg) => eprintln!("Error Refreshing Memory: {}", err_msg),
            }
        }
    }
}
