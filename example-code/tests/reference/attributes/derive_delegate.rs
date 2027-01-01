//! Code from `docs/reference/wiring/derive_delegate.md` — *`#[derive_delegate]`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/attributes/`.

/// The example at the top of the page.
pub mod example {
    use cgp::prelude::*;

    #[cgp_component(AreaCalculator)]
    #[derive_delegate(UseDelegate<Shape>)]
    pub trait CanCalculateArea<Shape> {
        fn area(&self, shape: &Shape) -> f64;
    }
}

/// ## Forms: a wrapper for each parameter, and the keys with parentheses.
pub mod forms {
    use cgp::prelude::*;

    pub struct UseInputTable<Components>(pub PhantomData<Components>);

    #[cgp_component(Computer)]
    #[derive_delegate(UseDelegate<Code>)]
    #[derive_delegate(UseInputTable<Input>)]
    pub trait CanCompute<Code, Input> {
        type Output;

        fn compute(&self, code: PhantomData<Code>, input: Input) -> Self::Output;
    }

    #[cgp_component(Pairer)]
    #[derive_delegate(UseDelegate<(Code, Input)>)]
    pub trait CanPair<Code, Input> {
        fn pair(&self, code: PhantomData<Code>, input: Input) -> Input;
    }

    #[cgp_component(Shower)]
    #[derive_delegate(UseDelegate<(Value,)>)]
    pub trait CanShow<Value> {
        fn show(&self, value: Value) -> String;
    }

    pub struct Double;

    #[cgp_impl(new DoubleIt)]
    impl<Code> Computer<Code, u64> {
        type Output = u64;

        fn compute(&self, _code: PhantomData<Code>, input: u64) -> u64 {
            input * 2
        }
    }

    #[cgp_impl(new NegateIt)]
    impl<Code> Computer<Code, i64> {
        type Output = i64;

        fn compute(&self, _code: PhantomData<Code>, input: i64) -> i64 {
            -input
        }
    }

    #[cgp_impl(new PairDouble)]
    impl Pairer<Double, u64> {
        fn pair(&self, _code: PhantomData<Double>, input: u64) -> u64 {
            input * 2
        }
    }

    #[cgp_impl(new ShowNumber)]
    impl Shower<u64> {
        fn show(&self, value: u64) -> String {
            value.to_string()
        }
    }

    pub struct App;

    delegate_components! {
        App {
            ComputerComponent: UseInputTable<new InputTable {
                u64: DoubleIt,
                i64: NegateIt,
            }>,
            PairerComponent: UseDelegate<new PairTable {
                (Double, u64): PairDouble,
            }>,
            ShowerComponent: UseDelegate<new ShowTable {
                (u64,): ShowNumber,
            }>,
        }
    }

    #[test]
    fn each_key_finds_its_provider() {
        assert_eq!(App.compute(PhantomData::<Double>, 4u64), 8);
        assert_eq!(App.compute(PhantomData::<Double>, 4i64), -4);
        assert_eq!(App.pair(PhantomData::<Double>, 3u64), 6);
        assert_eq!(App.show(5u64), "5");
    }
}

/// ## Errors: the name of a type in scope compiles, and is then the key of every lookup.
pub mod a_type_in_scope {
    use cgp::prelude::*;

    #[cgp_component(Shower)]
    #[derive_delegate(UseDelegate<String>)]
    pub trait CanShow<Value> {
        fn show(&self, value: Value) -> &'static str;
    }

    #[cgp_impl(new ShowAny)]
    impl<Value> Shower<Value> {
        fn show(&self, _value: Value) -> &'static str {
            "any"
        }
    }

    pub struct App;

    delegate_components! {
        App {
            ShowerComponent: UseDelegate<new ShowTable {
                String: ShowAny,
            }>,
        }
    }

    #[test]
    fn a_number_uses_the_entry_for_string() {
        assert_eq!(App.show(1u8), "any");
    }
}
