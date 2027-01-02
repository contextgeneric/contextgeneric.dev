//! Code from `docs/reference/extensible-data/builder-functions/use_builder.md` — *`#[use_builder]`*.

use crate::reference::builder_functions::{App, BuildCache, BuildDatabase, InitConfig};
use cgp::core::field::traits::FinalizeBuild;
use cgp::prelude::*;

/// The opening example.
#[cgp_builder]
#[use_type(HasErrorType.Error)]
#[use_builder(InitConfig => WithConfig, BuildDatabase => WithDatabase)]
pub fn init_with_database(name: &str) -> Result<WithDatabase, Error> {
    let with_config: WithConfig = Self::init_config(name, "4")?;

    Ok(with_config.build_database())
}

#[test]
fn the_names_stand_for_the_records() {
    let app = App::init_with_database("main").unwrap().build_cache().finalize_build();
    assert_eq!(app.cache.capacity, 4);
}

/// ### Several chains: the same fields, in another order.
#[cgp_builder]
#[use_builder(BuildDatabase, BuildCache => Built)]
#[use_builder(BuildCache, BuildDatabase => Built)]
pub fn build_in_either_order(self, database_first: bool) -> Built {
    if database_first {
        self.build_database().build_cache()
    } else {
        self.build_cache().build_database()
    }
}

#[test]
fn both_orders_end_at_one_record() {
    for first in [true, false] {
        let app = App::init_config("main", "4").unwrap().build_in_either_order(first);
        assert_eq!(app.finalize_build().cache.capacity, 4);
    }
}

/// ### Names: a step with arguments of its own.
pub mod a_generic_step {
    use core::fmt::Display;

    use cgp::core::field::traits::{FinalizeBuild, HasBuilder};
    use cgp::prelude::*;

    #[cgp_fn]
    #[builder(label => build_label)]
    pub fn make_label<T: Display>(&self, value: T) -> String {
        value.to_string()
    }

    #[cgp_builder]
    #[use_builder(BuildLabel<T> => Labeled)]
    pub fn build_twice_label<T: Display>(self, value: T) -> Labeled {
        self.build_label(value)
    }

    #[derive(CgpData)]
    pub struct Badge {
        pub label: String,
    }

    #[test]
    fn the_argument_is_passed_on() {
        assert_eq!(Badge::builder().build_twice_label(7).finalize_build().label, "7");
    }
}
