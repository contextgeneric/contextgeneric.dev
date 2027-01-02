//! Code from `docs/reference/crates-and-features.md`.

/// The section *Example*.
pub mod example {
    use cgp::core::field::traits::HasField;
    use cgp::prelude::*;

    #[derive(HasField)]
    pub struct Person {
        pub name: String,
    }

    #[cgp_fn]
    pub fn greet(&self, #[implicit] name: &str) -> String {
        format!("Hello, {name}!")
    }

    pub fn name_length<T>(value: &T) -> usize
    where
        T: HasField<Symbol!("name"), Value = String>,
    {
        value.get_field(PhantomData).len()
    }

    #[test]
    fn reads_the_name() {
        let person = Person {
            name: "Ada".to_owned(),
        };

        assert_eq!(person.greet(), "Hello, Ada!");
        assert_eq!(name_length(&person), 3);
    }
}

/// The section *The prelude*: each name that its table gives.
pub mod the_prelude {
    #[allow(unused_imports)]
    use cgp::prelude::{
        AnyLogLevel, CanFilterLog, CanLog, CanLogWithContext, CanRaiseError,
        CanRaiseErrorWithContext, CanWrapError, CanWrapErrorWithContext, DefaultNamespace,
        FormattedArguments, HasCommonLogFields, HasErrorType, LogEvent, PhantomData, UseDelegate,
        UseType,
    };
}

/// The section *Names outside the prelude*: each name that its table gives, from the module beside
/// it, and one or two names for a row without an example.
#[allow(unused_imports)]
pub mod names_outside_the_prelude {
    use cgp::core::base::traits::{ConcatPath, DisplayImplKind, ErrorImplKind, StaticFormat};
    use cgp::core::base::types::{IsImplemented, IsUnimplemented, PathCons};
    use cgp::core::component::{
        AsDyn, DefaultImpls1, DefaultImpls2, DelegateComponent, IsProviderFor, UseContext,
        UseDispatch, UseDyn,
    };
    use cgp::core::error::{ErrorRaiser, ErrorRaiserComponent};
    use cgp::core::field::impls::{CanUpcast, CloneField, IsPresent, UseField};
    use cgp::core::field::traits::{
        BuildField, ExtractField, FinalizeBuild, HasExtractor, HasField, HasFields,
    };
    use cgp::core::field::types::{
        Chars, Cons, Either, Field, Index, Life, MRef, Nil, Symbol, Void,
    };
    use cgp::core::log::{IgnoreLog, LevelInfo, Logger, LoggerComponent};
    use cgp::core::macros::blanket_trait;
    use cgp::core::types::{HasType, TypeProvider, UseDelegatedType};
    use cgp::extra::dispatch::MatchWithHandlers;
    use cgp::extra::error::{DebugError, RaiseFrom};
    use cgp::extra::field::impls::{HasOptionalBuilder, SetOptional};
    use cgp::extra::handler::{CanCompute, ComputerComponent, PipeHandlers, PromoteComputer};
    use cgp::extra::monad::monadic::and_then::AndThenMonadic;
    use cgp::extra::monad::providers::PipeMonadic;
    use cgp::extra::monad::traits::MonadicBind;
    use cgp::extra::run::CanRun;
    use cgp::extra::runtime::HasRuntime;
}
