use cgp::core::log::LogFields;

fn main() {
    let _ = LogFields::new(&["host", "port"], &[&8080u16]);
}
