use core::marker::PhantomData;

pub trait HasEntry<Key> {
    type Value;
}

pub trait HasStaticStringFor<Key> {
    fn static_string() -> &'static str;
}

pub struct Forward<Table, KeyB>(pub PhantomData<(Table, KeyB)>);

impl<Table, KeyA, KeyB> HasStaticStringFor<KeyA> for Forward<Table, KeyB>
where
    Table: HasEntry<KeyB>,
    Table::Value: HasStaticStringFor<KeyA>,
{
    fn static_string() -> &'static str {
        <Table::Value as HasStaticStringFor<KeyA>>::static_string()
    }
}

pub struct FooKey;

pub struct Loop;

impl HasEntry<FooKey> for Loop {
    type Value = Forward<Loop, FooKey>;
}

fn main() {
    // error[E0275]: overflow evaluating the requirement `Forward<Loop, FooKey>: HasStaticStringFor<FooKey>`
    <Forward<Loop, FooKey> as HasStaticStringFor<FooKey>>::static_string();
}
