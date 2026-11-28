pub trait HasEntry<Key> {
    type Value;
}

pub struct KeyForDescribe;

pub trait Describe {
    fn describe() -> &'static str;
}

impl<Table> Describe for Table
where
    Table: HasEntry<KeyForDescribe>,
    Table::Value: Describe,
{
    fn describe() -> &'static str {
        Table::Value::describe()
    }
}

pub struct Bar;

impl Describe for Bar {
    fn describe() -> &'static str {
        "Bar"
    }
}

pub struct Shadow;

impl HasEntry<KeyForDescribe> for Shadow {
    type Value = Bar;
}

// An implementation of its own, beside the entry:
impl Describe for Shadow {
    fn describe() -> &'static str {
        "Shadow"
    }
}

fn main() {}
