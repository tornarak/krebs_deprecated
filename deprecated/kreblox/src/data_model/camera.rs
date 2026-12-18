use nalgebra_glm::*;

extern crate serde;
use serde::{Deserialize, Serialize};

use libkrebs::mem::weak_foreign::{DeepVerifiable, Verifiable};

use super::*;

const NDC_AXES_RANGE: std::ops::RangeInclusive<f32> = -1.0..=1.0;

/// https://developer.roblox.com/en-us/api-reference/property/Camera/NearPlaneZ
///
/// > Most windows systems, all Xbox systems and most iOS systems support the more precise value of -0.1
const NEAR_PLANE: f32 = 0.1;

/// https://devforum.roblox.com/t/higher-far-clipping-plane-distance-in-vr/122392
///
/// >  A recent update extended the far clipping plane to 100k, but in VR it seems to remain at 5k. Why is this so?
///
/// let's see if this ends up being a problem
const FAR_PLANE: f32 = 100000.0;

#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct _Camera {
    pub inst: _Instance,
    // 0x000
    pub vftable: u32,
    // 0x004 - 0x018
    _unk: [u32; 5],
    // 0x018
    pub cframe: CFrame,
    // 0x024 - 0x164
    _unk1: [u32; 30],
    _unk2: [u32; 30],
    _unk3: [u32; 11],
    // 0x164
    pub screen_info: ScreenInfo,
}

#[repr(C)]
#[derive(Copy, Clone, Serialize, Deserialize, Debug)]
pub struct ScreenInfo {
    // 0x164
    pub fov: f32,
    // 0x168 - 0x16C
    _unk: [u32; 1],
    // 0x16C
    pub width: u16,
    // 0x16E
    pub height: u16,
}

impl std::fmt::Display for ScreenInfo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} x {} display with FOV of {} degrees",
            self.width,
            self.height,
            self.fov.to_degrees()
        )
    }
}

#[repr(C)]
#[derive(Copy, Clone, Serialize, Deserialize, Debug, PartialEq, Eq)]
pub struct ScreenCoords {
    pub x: u16,
    pub y: u16,
}

impl std::fmt::Display for ScreenCoords {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

impl ScreenInfo {
    pub fn get_aspect_ratio(&self) -> f32 {
        self.width as f32 / self.height as f32
    }

    pub fn get_projection(&self) -> Mat4 {
        //		dbg!(self);

        perspective::<f32>(self.get_aspect_ratio(), self.fov, NEAR_PLANE, FAR_PLANE)
    }
}

fn vec3_to_pos_vec4(v3: Vec3) -> Vec4 {
    vec4(v3[0], v3[1], v3[2], 1.0)
}

impl _Camera {
    pub fn get_cam_matrix(&self) -> Mat4 {
        self.cframe.to_model_matrix()
    }

    pub fn world_to_ndc(&self, position: Vec3) -> Vec3 {
        let view_matrix = inverse(&self.get_cam_matrix());

        let proj_matrix = self.screen_info.get_projection();

        let clip_vec = proj_matrix * view_matrix * vec3_to_pos_vec4(position);
        let ndc_vec = clip_vec / clip_vec[3];
        vec4_to_vec3(&ndc_vec)
    }

    pub fn ndc_to_screen(&self, ndc: Vec3) -> Option<ScreenCoords> {
        if !(ndc.iter().all(|coord| NDC_AXES_RANGE.contains(coord))) {
            None
        } else {
            let (x_percent, y_percent): (f32, f32) =
                ((0.5 * (ndc[0] + 1.0)), (0.5 * (ndc[1] + 1.0)));

            let (x, y) = (
                (x_percent * self.screen_info.width as f32).round() as u16,
                ((1.0 - y_percent) * self.screen_info.height as f32).round() as u16,
            );

            Some(ScreenCoords { x, y })
        }
    }

    pub fn world_to_screen(&self, vec: RblxVector3) -> Option<ScreenCoords> {
        let ndc = self.world_to_ndc(vec.to_na_vec3());
        self.ndc_to_screen(ndc)
    }
}

impl Verifiable for _Camera {
    fn verify_shallow(&self) -> Result<(), String> {
        self.inst.verify_shallow()?;
        self.cframe.verify_shallow()?;

        Ok(())
    }
}

impl DeepVerifiable<ScannerProcess> for _Camera {
    fn verify_deep(&self, rblx: &ScannerProcess, addr: u32) -> Result<(), String> {
        self.inst.verify_deep(rblx, addr)?;

        rblx.module_ptr("Camera Vftable", self.vftable)?;

        Ok(())
    }
}
