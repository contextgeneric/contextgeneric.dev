use core::any::type_name;
use core::marker::PhantomData;

pub trait HasEntry<Key> {
    type Value;
}

pub trait HasStaticStringFor<Key> {
    fn static_string() -> &'static str;
}

pub struct Lookup<Table>(pub PhantomData<Table>);

impl<Table, Key> HasStaticStringFor<Key> for Lookup<Table>
where
    Table: HasEntry<Key>,
{
    fn static_string() -> &'static str {
        type_name::<Table::Value>()
    }
}

// A blanket implementation with a key parameter, beside the `Lookup` reader:
impl<Table, Key> HasStaticStringFor<Key> for Table
where
    Table: HasEntry<Key>,
    Table::Value: HasStaticStringFor<Key>,
{
    fn static_string() -> &'static str {
        <Table::Value as HasStaticStringFor<Key>>::static_string()
    }
}

fn main() {}
