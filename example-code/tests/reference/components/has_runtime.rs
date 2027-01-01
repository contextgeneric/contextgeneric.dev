//! Code from `docs/reference/handlers/components/has_runtime.md` — *`HasRuntime`*.

/// The example at the top of the page.
pub mod example {
    use std::time::{SystemTime, UNIX_EPOCH};

    use cgp::core::component::UseFields;
    use cgp::extra::runtime::{
        HasRuntime, HasRuntimeType, RuntimeGetterComponent, runtime_type_provider,
    };
    use cgp::prelude::*;

    pub trait Clock {
        fn unix_time(&self) -> u64;
    }

    #[cgp_fn]
    #[uses(HasRuntime)]
    #[use_type(HasRuntimeType.Runtime)]
    pub fn is_expired(&self, deadline: u64) -> bool
    where
        Runtime: Clock,
    {
        self.runtime().unix_time() > deadline
    }

    pub struct SystemRuntime;

    impl Clock for SystemRuntime {
        fn unix_time(&self) -> u64 {
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |time| time.as_secs())
        }
    }

    #[derive(HasField)]
    pub struct App {
        pub runtime: SystemRuntime,
    }

    delegate_components! {
        App {
            namespace DefaultNamespace;
            type @cgp.extra.runtime.runtime_type_provider::Runtime = SystemRuntime;

            @cgp.extra.runtime.RuntimeGetterComponent: UseFields,
        }
    }

    #[test]
    fn the_clock_runs() {
        let app = App {
            runtime: SystemRuntime,
        };

        assert!(app.is_expired(0));
        assert!(!app.is_expired(u64::MAX));
    }
}

/// ## Forms: another field without the namespace, and a direct impl.
pub mod forms {
    use cgp::core::field::impls::UseField;
    use cgp::extra::runtime::{
        HasRuntime, HasRuntimeType, RuntimeGetterComponent, runtime_type_provider,
    };
    use cgp::prelude::*;

    use super::example::{Clock, IsExpired};

    pub struct FixedTime(pub u64);

    impl Clock for FixedTime {
        fn unix_time(&self) -> u64 {
            self.0
        }
    }

    #[derive(HasField)]
    pub struct Test {
        pub executor: FixedTime,
    }

    delegate_components! {
        Test {
            type runtime_type_provider::Runtime = FixedTime;

            RuntimeGetterComponent: UseField<Symbol!("executor")>,
        }
    }

    pub struct Direct(pub FixedTime);

    delegate_components! {
        Direct {
            namespace DefaultNamespace;
        }
    }

    impl HasRuntimeType for Direct {
        type Runtime = FixedTime;
    }

    impl HasRuntime for Direct {
        fn runtime(&self) -> &FixedTime {
            &self.0
        }
    }

    #[test]
    fn the_time_is_fixed() {
        assert!(
            Test {
                executor: FixedTime(5)
            }
            .is_expired(4)
        );
        assert!(!Direct(FixedTime(5)).is_expired(5));
    }
}
