pub trait HasEntry<Key> {
    type Value;
}

pub trait HasStaticStringFor<Key> {
    fn static_string() -> &'static str;
}

pub struct FooKey;

impl<Table> HasStaticStringFor<FooKey> for Table
where
    Table: HasEntry<FooKey>,
    Table::Value: HasStaticStringFor<FooKey>,
{
    fn static_string() -> &'static str {
        <Table::Value as HasStaticStringFor<FooKey>>::static_string()
    }
}

pub struct Bar;

impl HasStaticStringFor<FooKey> for Bar {
    fn static_string() -> &'static str {
        "Bar"
    }
}

pub struct Shadow;

impl HasEntry<FooKey> for Shadow {
    type Value = Bar;
}

// An implementation of its own, beside the entry:
impl HasStaticStringFor<FooKey> for Shadow {
    fn static_string() -> &'static str {
        "Shadow"
    }
}

fn main() {}
