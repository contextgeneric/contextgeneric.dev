//! *Modularity Hierarchy*, under *Tier 1*: another implementation for a type that the blanket one
//! covers.

pub trait CanEncode {
    fn encode(&self) -> Vec<u8>;
}

impl<Value: AsRef<[u8]>> CanEncode for Value {
    fn encode(&self) -> Vec<u8> {
        self.as_ref().to_vec()
    }
}

impl CanEncode for String {
    fn encode(&self) -> Vec<u8> {
        self.to_uppercase().into_bytes()
    }
}

fn main() {}
