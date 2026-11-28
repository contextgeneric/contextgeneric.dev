pub trait Describe {
    fn describe() -> &'static str;
}

// error[E0038]: the trait `Describe` is not dyn compatible
fn takes(_: &dyn Describe) {}

fn main() {}
