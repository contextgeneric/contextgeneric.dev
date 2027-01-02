//! `docs/reference/handlers/dispatch/index.md`, *Rules for the group*: two parts have the field
//! `width`.

use cgp::prelude::*;

use cgp::extra::dispatch::BuildAndMergeOutputs;
use cgp::extra::handler::ComputerComponent;

#[derive(CgpData)]
pub struct Settings {
    pub sensor: String,
    pub offset: f64,
    pub width: usize,
}

#[derive(CgpData)]
pub struct SensorPart {
    pub sensor: String,
    pub offset: f64,
}

#[derive(CgpData)]
pub struct DisplayPart {
    pub width: usize,
}

#[cgp_producer]
pub fn roof_sensor() -> SensorPart {
    SensorPart {
        sensor: "/dev/roof".to_owned(),
        offset: 0.5,
    }
}

#[cgp_producer]
pub fn small_display() -> DisplayPart {
    DisplayPart { width: 20 }
}

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.extra.handler.ComputerComponent: BuildAndMergeOutputs<Settings, Product![RoofSensor, SmallDisplay, SmallDisplay]>,
    }
}

check_components! {
    App {
        ComputerComponent: ((), ()),
    }
}

fn main() {}
