pub struct FooKey;

pub trait HasStaticStringFor<Key> {
    fn static_string() -> &'static str;
}

// error[E0038]: the trait `HasStaticStringFor` is not dyn compatible
fn takes(_: &dyn HasStaticStringFor<FooKey>) {}

fn main() {}
