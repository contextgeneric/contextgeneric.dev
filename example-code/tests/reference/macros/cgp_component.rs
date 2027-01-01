//! Code from `docs/reference/components/cgp_component.md` — *`#[cgp_component]`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/macros/`.

/// The example at the top of the page.
pub mod example {
    use cgp::prelude::*;

    #[cgp_component(AreaCalculator)]
    pub trait CanCalculateArea {
        fn area(&self) -> f64;
    }

    // The page names a provider and a context, and does not show them.
    #[cgp_impl(new UnitArea)]
    impl AreaCalculator {
        fn area(&self) -> f64 {
            1.0
        }
    }

    pub struct Unit;

    delegate_components! {
        Unit {
            AreaCalculatorComponent: UnitArea,
        }
    }

    check_components! {
        Unit {
            AreaCalculatorComponent,
        }
    }

    #[test]
    fn the_component_wires() {
        assert_eq!(Unit.area(), 1.0);
    }
}

/// ### Names
pub mod names {
    use cgp::prelude::*;

    #[cgp_component {
        provider: AreaCalculator,
        name: AreaComponent,
        context: Shape,
    }]
    pub trait CanCalculateArea {
        fn area(&self) -> f64;
    }

    // A provider names a renamed key, as the page says.
    #[cgp_impl(new UnitArea: AreaComponent)]
    impl AreaCalculator {
        fn area(&self) -> f64 {
            1.0
        }
    }

    pub struct Unit;

    delegate_components! {
        Unit {
            AreaComponent: UnitArea,
        }
    }

    check_components! {
        Unit {
            AreaComponent,
        }
    }
}

/// A key with a parameter, from ### Names.
pub mod a_key_with_a_parameter {
    use cgp::prelude::*;

    #[cgp_component {
        provider: AreaCalculator,
        name: AreaComponent<Shape>,
    }]
    pub trait CanCalculateArea<Shape> {
        fn area(&self, shape: &Shape) -> f64;
    }

    pub struct Square {
        pub side: f64,
    }

    #[cgp_impl(new SquareArea: AreaComponent<Square>)]
    impl AreaCalculator<Square> {
        fn area(&self, shape: &Square) -> f64 {
            shape.side * shape.side
        }
    }

    pub struct App;

    delegate_components! {
        App {
            AreaComponent<Square>: SquareArea,
        }
    }

    check_components! {
        App {
            AreaComponent<Square>: Square,
        }
    }

    #[test]
    fn the_key_with_a_parameter_wires() {
        assert_eq!(App.area(&Square { side: 3.0 }), 9.0);
    }
}

/// ### Items of the trait
pub mod items_of_the_trait {
    use cgp::prelude::*;

    #[cgp_component(RowReader)]
    pub trait CanReadRows {
        type Row: Clone;

        const LIMIT: usize = 100;

        fn read_row(&self, index: usize) -> Option<Self::Row>;

        fn limit(&self) -> usize {
            Self::LIMIT
        }
    }

    // The page says that a provider may leave the const and `limit` out.
    #[cgp_impl(new ReadNumbers)]
    impl RowReader {
        type Row = usize;

        fn read_row(&self, index: usize) -> Option<usize> {
            (index < 3).then_some(index)
        }
    }

    pub struct App;

    delegate_components! {
        App {
            RowReaderComponent: ReadNumbers,
        }
    }

    check_components! {
        App {
            RowReaderComponent,
        }
    }

    #[test]
    fn the_defaults_are_taken() {
        assert_eq!(App.limit(), 100);
        assert_eq!(App.read_row(0), Some(0));
        assert_eq!(App.read_row(3), None);
    }
}

/// The way around a default body that calls another method, and a borrow beside a second borrow.
pub mod ways_around {
    use cgp::prelude::*;

    #[cgp_component(OneGetter)]
    pub trait CanGetOne {
        fn one(&self) -> u32;
    }

    #[cgp_component(Doubler)]
    #[extend(CanGetOne)]
    pub trait CanDouble {
        fn two(&self) -> u32 {
            self.one() * 2
        }
    }

    #[cgp_component(Finder)]
    pub trait CanFind {
        fn find<'a>(&'a self, key: &str) -> &'a str;
    }
}

/// ### Companion attributes
pub mod companion_attributes {
    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowError;

    #[cgp_component(Loader)]
    #[use_type(HasErrorType.Error)]
    pub trait CanLoad {
        fn load(&self, path: &str) -> Result<String, Error>;
    }

    // The page shows the trait alone.
    #[cgp_impl(new LoadEcho)]
    #[use_type(HasErrorType.Error)]
    impl Loader {
        fn load(&self, path: &str) -> Result<String, Error> {
            Ok(format!("contents of {path}"))
        }
    }

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            LoaderComponent: LoadEcho,
        }
    }

    check_components! {
        App {
            LoaderComponent,
        }
    }

    #[test]
    fn the_component_loads() {
        assert_eq!(App.load("a.txt").unwrap(), "contents of a.txt");
    }
}

/// ## Expansion: the supertrait, and the parameters of the table. The listings were compared with
/// `cargo cgp expand`.
pub mod expansion {
    use cgp::prelude::*;

    #[cgp_auto_getter]
    pub trait HasName {
        fn name(&self) -> &str;
    }

    #[cgp_component(Greeter)]
    #[extend(HasName)]
    pub trait CanGreet {
        fn greet(&self) -> String;
    }

    #[cgp_component(Encoder)]
    pub trait CanEncode<Value, Format> {
        fn encode(&self, value: &Value, format: &Format) -> Vec<u8>;
    }

    #[cgp_component(ReferenceGetter)]
    pub trait HasReference<'a, T> {
        fn reference(&self) -> &'a T;
    }
}

/// `#[track_caller]` on a method, from ### Attributes on the trait.
pub mod track_caller {
    use core::panic::Location;

    use cgp::prelude::*;

    #[cgp_component(LineReporter)]
    pub trait CanReportLine {
        #[track_caller]
        fn report_line(&self) -> u32;
    }

    #[cgp_impl(new CallerLine)]
    impl LineReporter {
        fn report_line(&self) -> u32 {
            Location::caller().line()
        }
    }

    pub struct App;

    delegate_components! {
        App {
            LineReporterComponent: CallerLine,
        }
    }

    check_components! {
        App {
            LineReporterComponent,
        }
    }

    #[test]
    fn the_provider_reports_the_calling_line() {
        let expected = line!() + 1;
        let line = App.report_line();
        assert_eq!(line, expected);
    }
}
