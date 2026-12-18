use kreblox::data_model::{camera::*, *};
use libkrebs::mem::weak_foreign::ForeignPtr;

pub use super::{ESPPayload, PlayerInfo};
use lazy_static::lazy_static;

lazy_static! {
    static ref OFFSETS_3D: Vec<RblxVector3> = vec![
        RblxVector3::new(0.5, 0.0, 0.0),
        RblxVector3::new(0.0, 0.0, 0.5),
        RblxVector3::new(-0.5, 0.0, 0.0),
        RblxVector3::new(0.0, 0.0, -0.5)
    ];
}

pub fn get_payload(
    players: &[Player],
    where_am_i: u32,
    camera: &Camera,
) -> Result<ESPPayload, String> {
    let all_players_info = get_players_info(players, camera)?;
    let (mut me_vec, mut idiots): (Vec<PlayerInfo>, Vec<PlayerInfo>) = all_players_info
        .into_iter()
        .partition(|potential_idiot| potential_idiot.plr_addr == where_am_i);

    if me_vec.len() == 0 {
        Err(String::from("Unable to find local player"))
    } else {
        let yours_truly = me_vec.remove(0);
        idiots.sort_by_key(|idiot| {
            ((yours_truly.position - idiot.position).magnitude() * 10.0) as u64
        });

        Ok(ESPPayload {
            local_player: yours_truly,
            other_players: idiots,
        })
    }
}

pub fn get_players_info(plrs_vec: &[Player], camera: &Camera) -> Result<Vec<PlayerInfo>, String> {
    let cam = camera.get_value()?;

    Ok(plrs_vec
        .into_iter()
        .filter_map(|plr| match plr_to_info(&plr, &cam) {
            Ok(plr_info) => Some(plr_info),
            Err(msg) => {
                eprintln!(
                    r#"error getting player info of player "{}": {}"#,
                    name_or_err(&plr.clone().as_instance()),
                    msg
                );
                None
            }
        })
        .collect())
}

pub fn plr_to_info(plr: &Player, cam: &_Camera) -> Result<PlayerInfo, String> {
    let plr_addr = plr.addr;
    let p_char = plr.get_character()?;
    let name = name_or_err(&plr.clone().as_instance());

    let vital_part = get_vital_part(p_char)?;
    let position = vital_part.get_position()?;

    let center = cam.world_to_screen(position);

    let polygon = if let Some(_) = center {
        get_polygon(cam, position)
    } else {
        None
    };

    Ok(PlayerInfo {
        plr_addr,
        name,
        position,
        center,
        polygon,
    })
}

pub fn get_polygon(cam: &_Camera, position: RblxVector3) -> Option<Vec<ScreenCoords>> {
    let points_2d: Vec<Option<ScreenCoords>> = OFFSETS_3D
        .iter()
        .map(|offset| position + *offset)
        .map(|point| cam.world_to_screen(point))
        .collect();

    if points_2d.iter().all(Option::is_some) {
        Some(points_2d.into_iter().map(Option::unwrap).collect())
    } else {
        None
    }
}

pub fn name_or_err(inst: &Instance) -> String {
    inst.get_name().unwrap_or(String::from("NO_NAME"))
}

pub fn get_vital_part(chr: Instance) -> Result<Part, String> {
    match chr.find_first_child("Head")? {
        Some(head) => Ok(Part::from_instance(head)),
        None => match chr.find_first_child("HumanoidRootPart")? {
            Some(hrp) => Ok(Part::from_instance(hrp)),
            None => Err(format!(
                "Could not find Head or HumanoidRootPart of Character {}",
                name_or_err(&chr)
            )),
        },
    }
}
