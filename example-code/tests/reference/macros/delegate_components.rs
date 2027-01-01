//! Code from `docs/reference/wiring/delegate_components.md` — *`delegate_components!`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/macros/`.

/// The example at the top of the page, with its check.
pub mod example {
    use cgp::prelude::*;

    #[cgp_component(AreaCalculator)]
    pub trait CanCalculateArea {
        fn area(&self) -> f64;
    }

    #[cgp_impl(new RectangleArea)]
    impl AreaCalculator {
        fn area(&self, #[implicit] width: f64, #[implicit] height: f64) -> f64 {
            width * height
        }
    }

    #[derive(HasField)]
    pub struct Rectangle {
        pub width: f64,
        pub height: f64,
    }

    delegate_components! {
        Rectangle {
            AreaCalculatorComponent: RectangleArea,
        }
    }

    check_components! {
        Rectangle {
            AreaCalculatorComponent,
        }
    }

    #[test]
    fn the_entry_gives_the_method() {
        assert_eq!(
            Rectangle {
                width: 2.0,
                height: 3.0
            }
            .area(),
            6.0
        );
    }
}

/// ## Forms: statements before entries. The page leaves out the definitions.
pub mod forms {
    use cgp::prelude::*;

    pub struct Rectangle {
        pub width: f64,
        pub height: f64,
    }

    pub struct Circle {
        pub radius: f64,
    }

    #[cgp_component(AreaCalculator)]
    pub trait CanCalculateArea<Shape> {
        fn area(&self, shape: &Shape) -> f64;
    }

    #[cgp_impl(new RectangleArea)]
    impl AreaCalculator<Rectangle> {
        fn area(&self, shape: &Rectangle) -> f64 {
            shape.width * shape.height
        }
    }

    #[cgp_impl(new CircleArea)]
    impl AreaCalculator<Circle> {
        fn area(&self, shape: &Circle) -> f64 {
            3.0 * shape.radius * shape.radius
        }
    }

    #[cgp_component(Greeter)]
    pub trait CanGreet {
        fn greet(&self) -> String;
    }

    #[cgp_impl(new GreetHello)]
    impl Greeter {
        fn greet(&self) -> String {
            "Hello!".to_owned()
        }
    }

    #[cgp_component(Loader)]
    pub trait CanLoad {
        fn load(&self) -> String;
    }

    #[cgp_component(Saver)]
    pub trait CanSave {
        fn save(&self) -> String;
    }

    pub struct UseFolder;

    #[cgp_impl(UseFolder)]
    impl Loader {
        fn load(&self) -> String {
            "loaded".to_owned()
        }
    }

    #[cgp_impl(UseFolder)]
    impl Saver {
        fn save(&self) -> String {
            "saved".to_owned()
        }
    }

    #[cgp_type]
    pub trait HasScalarType {
        type Scalar;
    }

    pub struct App;

    delegate_components! {
        App {
            open AreaCalculatorComponent;
            type scalar_type_provider::Scalar = f64;

            GreeterComponent: GreetHello,
            [LoaderComponent, SaverComponent]: UseFolder,

            @AreaCalculatorComponent.Rectangle: RectangleArea,
            @AreaCalculatorComponent.Circle: CircleArea,
        }
    }

    check_components! {
        App {
            AreaCalculatorComponent: [Rectangle, Circle],
            GreeterComponent,
            LoaderComponent,
            SaverComponent,
            ScalarTypeProviderComponent,
        }
    }

    #[test]
    fn each_entry_serves() {
        assert_eq!(App.area(&Circle { radius: 1.0 }), 3.0);
        assert_eq!(App.save(), "saved");
    }
}

/// ### The target: a table for a family of types, and `new` with parameters.
pub mod the_target {
    use cgp::prelude::*;

    #[cgp_component(Greeter)]
    pub trait CanGreet {
        fn greet(&self) -> String;
    }

    #[cgp_impl(new GreetHello)]
    impl Greeter {
        fn greet(&self) -> String {
            "Hello!".to_owned()
        }
    }

    pub struct Stack<T>(pub Vec<T>);

    delegate_components! {
        <T: Clone> Stack<T> {
            GreeterComponent: GreetHello,
        }
    }

    delegate_components! {
        <T> new StackComponents<T> {
            GreeterComponent: GreetHello,
        }
    }

    delegate_components! {
        <const N: usize> new ArrayComponents<N> {
            GreeterComponent: GreetHello,
        }
    }

    pub struct App;

    delegate_components! {
        App {
            GreeterComponent: StackComponents<u8>,
        }
    }

    pub struct Other;

    delegate_components! {
        Other {
            GreeterComponent: ArrayComponents<3>,
        }
    }

    #[test]
    fn each_target_greets() {
        assert_eq!(Stack(vec![1u8]).greet(), "Hello!");
        assert_eq!(App.greet(), "Hello!");
        assert_eq!(Other.greet(), "Hello!");
    }
}

/// ### A provider for each type: one parameter, with a provider for two shapes.
pub mod open_with_one_parameter {
    use cgp::prelude::*;

    pub struct Rectangle {
        pub width: f64,
        pub height: f64,
    }

    pub struct Circle;

    pub struct Ellipse;

    #[cgp_component(AreaCalculator)]
    pub trait CanCalculateArea<Shape> {
        fn area(&self, shape: &Shape) -> f64;
    }

    #[cgp_impl(new RectangleArea)]
    impl AreaCalculator<Rectangle> {
        fn area(&self, shape: &Rectangle) -> f64 {
            shape.width * shape.height
        }
    }

    #[cgp_impl(new CurveArea)]
    impl<Shape> AreaCalculator<Shape> {
        fn area(&self, _shape: &Shape) -> f64 {
            1.0
        }
    }

    pub struct App;

    delegate_components! {
        App {
            open AreaCalculatorComponent;

            @AreaCalculatorComponent.Rectangle: RectangleArea,
            @AreaCalculatorComponent.{Circle, Ellipse}: CurveArea,
        }
    }

    check_components! {
        App {
            AreaCalculatorComponent: [Rectangle, Circle, Ellipse],
        }
    }

    #[test]
    fn the_braces_cover_two_shapes() {
        assert_eq!(App.area(&Ellipse), 1.0);
        assert_eq!(
            App.area(&Rectangle {
                width: 2.0,
                height: 3.0
            }),
            6.0
        );
    }
}

/// ### A provider for each type: a trait with two parameters.
pub mod open_with_two_parameters {
    use cgp::prelude::*;

    pub struct Rectangle {
        pub width: f64,
        pub height: f64,
    }

    pub struct Circle {
        pub radius: f64,
    }

    #[cgp_component(Computer)]
    pub trait CanCompute<Code, Input> {
        type Output;

        fn compute(&self, code: PhantomData<Code>, input: Input) -> Self::Output;
    }

    pub struct Area;

    pub struct Perimeter;

    #[cgp_impl(new DescribeCircle)]
    impl<Code> Computer<Code, Circle> {
        type Output = String;

        fn compute(&self, _code: PhantomData<Code>, input: Circle) -> String {
            format!("a circle of radius {}", input.radius)
        }
    }

    #[cgp_impl(new RectangleArea)]
    impl Computer<Area, Rectangle> {
        type Output = f64;

        fn compute(&self, _code: PhantomData<Area>, input: Rectangle) -> f64 {
            input.width * input.height
        }
    }

    #[cgp_impl(new RectanglePerimeter)]
    impl Computer<Perimeter, Rectangle> {
        type Output = f64;

        fn compute(&self, _code: PhantomData<Perimeter>, input: Rectangle) -> f64 {
            2.0 * (input.width + input.height)
        }
    }

    pub struct App;

    delegate_components! {
        App {
            open ComputerComponent;

            @ComputerComponent.<Code> Code.Circle: DescribeCircle,
            @ComputerComponent.Area.Rectangle: RectangleArea,
            @ComputerComponent.Perimeter.Rectangle: RectanglePerimeter,
        }
    }

    check_components! {
        App {
            ComputerComponent: [(Area, Circle), (Perimeter, Circle), (Area, Rectangle), (Perimeter, Rectangle)],
        }
    }

    #[test]
    fn the_path_has_a_segment_for_each_parameter() {
        let circle = || Circle { radius: 1.0 };
        let rectangle = || Rectangle {
            width: 2.0,
            height: 3.0,
        };

        assert_eq!(
            App.compute(PhantomData::<Area>, circle()),
            "a circle of radius 1"
        );
        assert_eq!(
            App.compute(PhantomData::<Perimeter>, circle()),
            "a circle of radius 1"
        );
        assert_eq!(App.compute(PhantomData::<Area>, rectangle()), 6.0);
        assert_eq!(App.compute(PhantomData::<Perimeter>, rectangle()), 10.0);
    }
}

/// ### A provider for each type: the full path, for a component with a prefix.
pub mod open_and_a_prefix {
    use cgp::prelude::*;

    pub struct Rectangle {
        pub width: f64,
        pub height: f64,
    }

    #[cgp_component(AreaCalculator)]
    #[prefix(@app in DefaultNamespace)]
    pub trait CanCalculateArea<Shape> {
        fn area(&self, shape: &Shape) -> f64;
    }

    #[cgp_impl(new RectangleArea)]
    impl AreaCalculator<Rectangle> {
        fn area(&self, shape: &Rectangle) -> f64 {
            shape.width * shape.height
        }
    }

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @app.AreaCalculatorComponent.Rectangle: RectangleArea,
        }
    }

    check_components! {
        App {
            AreaCalculatorComponent: Rectangle,
        }
    }
}

/// ### An abstract type: the error type.
pub mod the_type_statement {
    use cgp::core::error::error_type_provider::Error;
    use cgp::prelude::*;

    pub struct App;

    delegate_components! {
        App {
            type Error = anyhow::Error;
        }
    }

    #[test]
    fn the_error_is_set() {
        let _: <App as HasErrorType>::Error = anyhow::anyhow!("error");
    }
}

/// ### An abstract type: each form of the left side.
pub mod the_left_side_of_type {
    use cgp::prelude::*;

    use height_type_provider::Height;
    use width_type_provider::Width;

    use label_type_provider::Label;
    use value_type_provider::Value;

    #[cgp_type]
    #[prefix(@app.size in DefaultNamespace)]
    pub trait HasWidthType {
        type Width;
    }

    #[cgp_type]
    #[prefix(@app.size in DefaultNamespace)]
    pub trait HasHeightType {
        type Height;
    }

    #[cgp_type { name: ValueKey<Tag> }]
    pub trait HasValueType<Tag> {
        type Value;
    }

    pub struct NameTag;

    #[cgp_type]
    pub trait HasLabelType<Kind> {
        type Label;
    }

    pub struct Short;

    delegate_components! {
        Short {
            type Width = u32;
            type HeightTypeProviderComponent = u32;
        }
    }

    pub struct Module;

    delegate_components! {
        Module {
            type width_type_provider::Width = u32;
        }
    }

    pub struct List;

    delegate_components! {
        List {
            type [Width, Height] = u32;
        }
    }

    pub struct Argument;

    delegate_components! {
        Argument {
            type Value<NameTag> = String;
        }
    }

    pub struct Parameter;

    delegate_components! {
        Parameter {
            type <Tag> Value<Tag> = Vec<Tag>;
        }
    }

    use cgp::core::error::error_type_provider::Error;

    pub struct Joined;

    delegate_components! {
        Joined {
            namespace DefaultNamespace;
            type @cgp.core.error.Error = String;
            type @app.size.{Width, Height} = u32;
        }
    }

    pub struct Opened;

    delegate_components! {
        Opened {
            open Label;
            type @Label.u32 = String;
        }
    }

    check_components! {
        Short {
            WidthTypeProviderComponent,
            HeightTypeProviderComponent,
        }
    }

    check_components! {
        List {
            WidthTypeProviderComponent,
            HeightTypeProviderComponent,
        }
    }

    check_components! {
        Joined {
            WidthTypeProviderComponent,
            HeightTypeProviderComponent,
        }
    }

    #[test]
    fn each_form_sets_the_type() {
        let _: <Module as HasWidthType>::Width = 1u32;
        let _: <Argument as HasValueType<NameTag>>::Value = String::new();
        let _: <Parameter as HasValueType<u8>>::Value = vec![1u8];
        let _: <Joined as HasErrorType>::Error = String::new();
        let _: <Opened as HasLabelType<u32>>::Label = String::new();
    }
}

/// ### An abstract type: the two mistakes that compile.
pub mod two_mistakes_that_compile {
    use cgp::prelude::*;

    #[cgp_type]
    #[prefix(@app.size in DefaultNamespace)]
    pub trait HasWidthType {
        type Width;
    }

    #[cgp_type]
    #[prefix(@app.size in DefaultNamespace)]
    pub trait HasHeightType {
        type Height;
    }

    use height_type_provider::Height;
    use width_type_provider::Width;

    pub struct SameWord;

    delegate_components! {
        SameWord {
            type Width = Width;
            type Height = u32;
        }
    }

    pub struct Dot;

    delegate_components! {
        Dot {
            namespace DefaultNamespace;
            type @app.size.width_type_provider.Width = u32;
        }
    }

    #[test]
    fn the_type_is_the_key() {
        let _: <SameWord as HasWidthType>::Width = WidthTypeProviderComponent;
    }
}

/// ### Keys: a list, paths with brackets, parameters, an empty list, and a slice.
pub mod keys {
    use cgp::prelude::*;

    #[cgp_component(Computer)]
    pub trait CanCompute<Code, Input> {
        type Output;

        fn compute(&self, code: PhantomData<Code>, input: Input) -> Self::Output;
    }

    pub struct Eval;

    pub struct Print;

    #[cgp_impl(new Name)]
    impl<Code, Input> Computer<Code, Input> {
        type Output = &'static str;

        fn compute(&self, _code: PhantomData<Code>, _input: Input) -> &'static str {
            core::any::type_name::<Input>()
        }
    }

    pub struct Square;

    delegate_components! {
        Square {
            open ComputerComponent;

            []: Name,
            @ComputerComponent.[Eval, Print].[u8, u16]: Name,
        }
    }

    pub struct Curly;

    delegate_components! {
        Curly {
            open ComputerComponent;

            @ComputerComponent.{Eval, Print.{u8, u16}}: Name,
        }
    }

    #[cgp_component(Shower)]
    pub trait CanShow<Value: ?Sized> {
        fn show(&self, value: &Value) -> String;
    }

    #[cgp_impl(new ShowDebug)]
    impl<Value: core::fmt::Debug + ?Sized> Shower<Value> {
        fn show(&self, value: &Value) -> String {
            format!("{value:?}")
        }
    }

    pub struct App;

    delegate_components! {
        App {
            open ShowerComponent;

            @ShowerComponent.[[u8]]: ShowDebug,
            @ShowerComponent.<'a, T: ?Sized> &'a T: ShowDebug,
        }
    }

    #[test]
    fn the_keys_serve_their_types() {
        assert_eq!(Square.compute(PhantomData::<Print>, 1u16), "u16");
        assert_eq!(Curly.compute(PhantomData::<Eval>, 1u64), "u64");
        assert_eq!(CanShow::<[u8]>::show(&App, &[1, 2]), "[1, 2]");
        assert_eq!(App.show(&"x"), "\"x\"");
    }
}

/// ### Operators: one entry for two components, `->`, and a redirect of a path.
pub mod operators {
    use cgp::prelude::*;

    #[cgp_component(Loader)]
    pub trait CanLoad {
        fn load(&self) -> String;
    }

    #[cgp_component(Saver)]
    pub trait CanSave {
        fn save(&self) -> String;
    }

    pub struct UseFolder;

    #[cgp_impl(UseFolder)]
    impl Loader {
        fn load(&self) -> String {
            "loaded".to_owned()
        }
    }

    #[cgp_impl(UseFolder)]
    impl Saver {
        fn save(&self) -> String {
            "saved".to_owned()
        }
    }

    #[cgp_component(Greeter)]
    #[prefix(@app in DefaultNamespace)]
    pub trait CanGreet {
        fn greet(&self) -> String;
    }

    #[cgp_impl(new GreetHello)]
    impl Greeter {
        fn greet(&self) -> String {
            "Hello!".to_owned()
        }
    }

    pub struct App;

    delegate_components! {
        App {
            [LoaderComponent, SaverComponent] => @storage,

            @storage: UseFolder,
        }
    }

    delegate_components! {
        new Storage {
            LoaderComponent: UseFolder,
        }
    }

    pub struct Other;

    delegate_components! {
        Other {
            namespace DefaultNamespace;

            LoaderComponent -> Storage,

            @app => @mine,

            @mine.GreeterComponent: GreetHello,
        }
    }

    #[test]
    fn the_lookups_end_at_the_providers() {
        assert_eq!(App.load(), "loaded");
        assert_eq!(App.save(), "saved");
        assert_eq!(Other.load(), "loaded");
        assert_eq!(Other.greet(), "Hello!");
    }
}

/// ### Attributes: the doc comment of a new table.
pub mod attributes {
    use cgp::prelude::*;

    #[cgp_component(Greeter)]
    pub trait CanGreet {
        fn greet(&self) -> String;
    }

    #[cgp_impl(new GreetHello)]
    impl Greeter {
        fn greet(&self) -> String {
            "Hello!".to_owned()
        }
    }

    delegate_components! {
        /// The providers for greetings.
        new GreetingComponents {
            GreeterComponent: GreetHello,
        }
    }
}

/// ### Nested tables, and a constant as a parameter of the inner table.
pub mod nested_tables {
    use cgp::prelude::*;

    pub struct Rectangle {
        pub width: f64,
        pub height: f64,
    }

    pub struct Circle {
        pub radius: f64,
    }

    #[cgp_component(AreaCalculator)]
    #[derive_delegate(UseDelegate<Shape>)]
    pub trait CanCalculateArea<Shape> {
        fn area(&self, shape: &Shape) -> f64;
    }

    #[cgp_impl(new RectangleArea)]
    impl AreaCalculator<Rectangle> {
        fn area(&self, shape: &Rectangle) -> f64 {
            shape.width * shape.height
        }
    }

    #[cgp_impl(new CircleArea)]
    impl AreaCalculator<Circle> {
        fn area(&self, shape: &Circle) -> f64 {
            3.0 * shape.radius * shape.radius
        }
    }

    pub struct App;

    delegate_components! {
        App {
            AreaCalculatorComponent: UseDelegate<new AreaComponents {
                Rectangle: RectangleArea,
                Circle: CircleArea,
            }>,
        }
    }

    check_components! {
        App {
            AreaCalculatorComponent: [Rectangle, Circle],
        }
    }

    pub struct ArrayKey<const N: usize>;

    pub struct ArrayValue<const N: usize>;

    pub struct Arrays;

    delegate_components! {
        Arrays {
            <const N: usize> ArrayKey<N>: UseDelegate<new ArrayTable<const N: usize> {
                u8: ArrayValue<N>,
            }>,
        }
    }

    #[test]
    fn the_inner_table_chooses() {
        assert_eq!(App.area(&Circle { radius: 1.0 }), 3.0);
    }
}

/// ## Refused forms: what the page proposes for a key from a module called `open`, and for an
/// associated type.
pub mod instead_of_refused_forms {
    use cgp::prelude::*;

    #[cgp_component(Greeter)]
    pub trait CanGreet {
        fn greet(&self) -> String;
    }

    #[cgp_impl(new GreetHello)]
    impl Greeter {
        fn greet(&self) -> String {
            "Hello!".to_owned()
        }
    }

    pub mod open {
        pub use super::GreeterComponent;
    }

    pub trait HasKey {
        type Key;
    }

    pub struct Foo;

    impl HasKey for Foo {
        type Key = GreeterComponent;
    }

    type Key = <Foo as HasKey>::Key;

    pub struct App;

    delegate_components! {
        App {
            self::open::GreeterComponent: GreetHello,
        }
    }

    pub struct Other;

    delegate_components! {
        Other {
            Key: GreetHello,
        }
    }

    #[test]
    fn both_keys_work() {
        assert_eq!(App.greet(), "Hello!");
        assert_eq!(Other.greet(), "Hello!");
    }
}

/// ## Refused forms: the open bug by which `new` declares a parameter called `u8`.
#[allow(non_camel_case_types)]
pub mod new_with_an_argument {
    use cgp::prelude::*;

    #[cgp_component(Greeter)]
    pub trait CanGreet {
        fn greet(&self) -> String;
    }

    #[cgp_impl(new GreetHello)]
    impl Greeter {
        fn greet(&self) -> String {
            "Hello!".to_owned()
        }
    }

    delegate_components! {
        new ByteComponents<u8> {
            GreeterComponent: GreetHello,
        }
    }

    #[test]
    fn the_struct_takes_any_type() {
        let _ = ByteComponents::<String>(PhantomData);
    }
}
