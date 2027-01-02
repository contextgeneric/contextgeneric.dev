//! `docs/reference/type-level/life.md`, *Errors*: the lifetime is a parameter as well.

use cgp::prelude::*;

use cgp::core::field::traits::HasField;
use cgp::core::field::types::Life;
#[cgp_component(ReferenceGetter)]
pub trait HasReference<'a, T: 'a + ?Sized> {
    fn get_reference(&self) -> &'a T;
}

pub struct Config {
    pub name: String,
}

#[cgp_impl(new GetConfig)]
#[uses(HasField<Symbol!("config"), Value = &'a Config>)]
impl<'a> ReferenceGetter<'a, Config> {
    fn get_reference(&self) -> &'a Config {
        self.get_field(PhantomData::<Symbol!("config")>)
    }
}

#[derive(HasField)]
pub struct App<'a> {
    pub config: &'a Config,
}

delegate_components! {
    <'a> App<'a> {
        ReferenceGetterComponent: GetConfig,
    }
}

check_components! {
    <'a> App<'a> {
        ReferenceGetterComponent: Config,
    }
}

fn main() {}
