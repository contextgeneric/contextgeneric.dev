//! *Extensible variants*, under *Taking an enum apart*: the chain leaves out the `Label`.

use cgp::prelude::*;

#[derive(Debug, PartialEq, CgpData)]
pub enum Reading {
    Temperature(u64),
    Label(String),
}

#[derive(Debug, PartialEq, CgpData)]
pub enum ExtendedReading {
    Temperature(u64),
    Label(String),
    Flag(bool),
}

pub fn extend_by_hand(reading: Reading) -> ExtendedReading {
    match reading {
        Reading::Temperature(value) => ExtendedReading::Temperature(value),
        Reading::Label(text) => ExtendedReading::Label(text),
    }
}

use cgp::core::field::traits::{ExtractField, FinalizeExtract, HasExtractor};

pub fn describe(reading: Reading) -> String {
    let rest = match reading
        .to_extractor()
        .extract_field(PhantomData::<Symbol!("Temperature")>)
    {
        Ok(celsius) => return format!("{celsius} °C"),
        Err(rest) => rest,
    };

    rest.finalize_extract()
}

fn main() {}
