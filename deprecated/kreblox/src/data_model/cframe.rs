use std::ops::{Add, Sub};

use nalgebra_glm::*;

extern crate serde;
use serde::{Deserialize, Serialize};

use libkrebs::mem::weak_foreign::Verifiable;

#[repr(C)]
#[derive(Copy, Clone, Serialize, Deserialize, Debug, PartialEq)]
pub struct RblxVector3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl RblxVector3 {
    pub fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    pub fn to_na_vec3(&self) -> Vec3 {
        vec3(self.x, self.y, self.z)
    }

    pub fn magnitude(&self) -> f32 {
        (self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
    }
}

impl Add for RblxVector3 {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self {
            x: self.x + other.x,
            y: self.y + other.y,
            z: self.z + other.z,
        }
    }
}

impl Sub for RblxVector3 {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        Self {
            x: self.x - other.x,
            y: self.y - other.y,
            z: self.z - other.z,
        }
    }
}

// size 0x0C
#[repr(C)]
#[derive(Copy, Clone, Serialize, Deserialize, Debug, PartialEq)]
pub struct CFrame {
    pub rotation: [[f32; 3]; 3],
    pub position: RblxVector3,
}

impl CFrame {
    pub fn from_vec(position: RblxVector3) -> Self {
        Self {
            rotation: [[0.0, 0.0, 0.0], [0.0, 0.0, 0.0], [0.0, 0.0, 0.0]],
            position,
        }
    }

    pub fn get_rotation(&self) -> Mat3 {
        mat3(
            self.rotation[0][0],
            self.rotation[0][1],
            self.rotation[0][2],
            self.rotation[1][0],
            self.rotation[1][1],
            self.rotation[1][2],
            self.rotation[2][0],
            self.rotation[2][1],
            self.rotation[2][2],
        )
    }

    pub fn to_model_matrix(&self) -> Mat4 {
        mat4(
            self.rotation[0][0],
            self.rotation[0][1],
            self.rotation[0][2],
            self.position.x,
            self.rotation[1][0],
            self.rotation[1][1],
            self.rotation[1][2],
            self.position.y,
            self.rotation[2][0],
            self.rotation[2][1],
            self.rotation[2][2],
            self.position.z,
            0.0,
            0.0,
            0.0,
            1.0,
        )
    }
}

// Weird edge cases: https://devforum.roblox.com/t/technical-why-do-cameras-behave-like-this-with-modified-cframes/246817
impl Verifiable for CFrame {
    fn verify_shallow(&self) -> Result<(), String> {
        if self
            .rotation
            .iter()
            .all(|row| row.iter().all(|rot| *rot <= 1.0f32))
        {
            Ok(())
        } else {
            Err(String::from("Invalid Rotation Matrix"))
        }
    }
}
