//! Code from `docs/reference/enum-dispatch/derive_dispatch.md` — *`#[derive_dispatch]`*.
//!
//! The opening example is the component of the group page, in `enum_dispatch.rs`.

/// ### The marked value: the receiver.
pub mod the_receiver {
    use cgp::core::component::UseDispatch;
    use cgp::prelude::*;

    #[cgp_component(PerimeterCalculator)]
    #[derive_dispatch]
    pub trait HasPerimeter {
        fn perimeter(#[dispatch] &self) -> f64;
    }

    impl HasPerimeter for Circle {
        fn perimeter(&self) -> f64 {
            2.0 * core::f64::consts::PI * self.radius
        }
    }

    impl HasPerimeter for Rectangle {
        fn perimeter(&self) -> f64 {
            2.0 * (self.width + self.height)
        }
    }

    delegate_components! {
        AnyShape {
            PerimeterCalculatorComponent: UseDispatch,
        }
    }

    #[derive(CgpData)]
    pub enum AnyShape {
        Circle(Circle),
        Rectangle(Rectangle),
    }

    pub struct Circle {
        pub radius: f64,
    }

    pub struct Rectangle {
        pub width: f64,
        pub height: f64,
    }

    check_components! {
        AnyShape {
            PerimeterCalculatorComponent,
        }
    }

    #[test]
    fn the_enum_is_the_context() {
        let shape = AnyShape::Rectangle(Rectangle { width: 2.0, height: 3.0 });
        assert_eq!(shape.perimeter(), 10.0);
    }
}

/// ### The marked value: the three forms, at any position, with further arguments.
pub mod the_marked_value {
    use cgp::core::component::UseDispatch;
    use cgp::prelude::*;

    #[cgp_component(ShapeEditor)]
    #[derive_dispatch]
    pub trait CanEditShape<Shape> {
        fn scale(&self, factor: f64, #[dispatch] shape: &mut Shape);

        fn into_size<Unit: From<f64>>(&self, #[dispatch] shape: Shape) -> Unit;
    }

    #[derive(CgpData)]
    pub enum AnyShape {
        Square(Square),
        Line(Line),
    }

    pub struct Square(pub f64);
    pub struct Line(pub f64);

    #[cgp_impl(new EditSquare)]
    impl ShapeEditor<Square> {
        fn scale(&self, factor: f64, shape: &mut Square) {
            shape.0 *= factor;
        }

        fn into_size<Unit: From<f64>>(&self, shape: Square) -> Unit {
            (shape.0 * shape.0).into()
        }
    }

    #[cgp_impl(new EditLine)]
    impl ShapeEditor<Line> {
        fn scale(&self, factor: f64, shape: &mut Line) {
            shape.0 *= factor;
        }

        fn into_size<Unit: From<f64>>(&self, shape: Line) -> Unit {
            shape.0.into()
        }
    }

    pub struct App;

    delegate_components! {
        App {
            open ShapeEditorComponent;

            @ShapeEditorComponent.Square: EditSquare,
            @ShapeEditorComponent.Line: EditLine,
            @ShapeEditorComponent.AnyShape: UseDispatch,
        }
    }

    check_components! {
        App {
            ShapeEditorComponent: AnyShape,
        }
    }

    #[test]
    fn each_form_dispatches() {
        let mut shape = AnyShape::Square(Square(2.0));
        App.scale(2.0, &mut shape);
        let size: f64 = App.into_size(shape);
        assert_eq!(size, 16.0);
    }
}

/// ### The rest of the trait: an associated type, an imported one, an async method, and a variant
/// without fields.
pub mod the_rest_of_the_trait {
    use cgp::core::component::UseDispatch;
    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowError;

    #[cgp_component(EventHandler)]
    #[async_trait]
    #[derive_dispatch]
    #[use_type(HasErrorType.Error)]
    pub trait CanHandleEvent<Event> {
        type Reply;

        async fn handle_event(&self, #[dispatch] event: &Event) -> Result<Self::Reply, Error>;
    }

    #[derive(CgpData)]
    pub enum AnyEvent {
        Message(Message),
        Closed,
    }

    pub struct Message(pub String);

    #[cgp_impl(new EchoMessage)]
    #[use_type(HasErrorType.Error)]
    impl EventHandler<Message> {
        type Reply = String;

        async fn handle_event(&self, event: &Message) -> Result<String, Error> {
            Ok(event.0.clone())
        }
    }

    #[cgp_impl(new SayGoodbye)]
    #[use_type(HasErrorType.Error)]
    impl EventHandler<Nil> {
        type Reply = String;

        async fn handle_event(&self, _event: &Nil) -> Result<String, Error> {
            Ok("goodbye".to_owned())
        }
    }

    use cgp::core::field::types::Nil;

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;
            open EventHandlerComponent;

            @cgp.core.error: UseAnyhowError,
            @EventHandlerComponent.Message: EchoMessage,
            @EventHandlerComponent.Nil: SayGoodbye,
            @EventHandlerComponent.AnyEvent: UseDispatch,
        }
    }

    check_components! {
        App {
            EventHandlerComponent: AnyEvent,
        }
    }

    #[test]
    fn a_variant_without_fields_has_the_payload_nil() {
        let reply = futures::executor::block_on(App.handle_event(&AnyEvent::Closed));
        assert_eq!(reply.unwrap(), "goodbye");
    }

    #[test]
    fn the_future_is_send() {
        fn is_send<T: Send>(_: &T) {}
        let event = AnyEvent::Closed;
        let future = App.handle_event(&event);
        is_send(&future);
    }
}

/// ### Errors: the forms that replace the rejected ones.
pub mod errors {
    use cgp::core::component::UseDispatch;
    use cgp::prelude::*;
    use std::borrow::Cow;

    /// An enum that borrows, dispatched by value.
    #[cgp_component(Printer)]
    #[derive_dispatch]
    pub trait CanPrint<T> {
        fn print(&self, #[dispatch] value: T) -> String;

        fn label<'a>(&self, #[dispatch] value: T, name: &'a str) -> Cow<'a, str>;
    }

    #[derive(CgpData)]
    pub enum Token<'a> {
        Word(Word<'a>),
    }

    pub struct Word<'a>(pub &'a str);

    #[cgp_impl(new PrintWord)]
    impl<'a> Printer<Word<'a>> {
        fn print(&self, value: Word<'a>) -> String {
            value.0.to_owned()
        }

        fn label<'b>(&self, _value: Word<'a>, name: &'b str) -> Cow<'b, str> {
            Cow::Borrowed(name)
        }
    }

    pub struct App;

    delegate_components! {
        App {
            open PrinterComponent;

            @PrinterComponent.<'a> Word<'a>: PrintWord,
            @PrinterComponent.<'a> Token<'a>: UseDispatch,
        }
    }

    #[test]
    fn a_borrowing_enum_dispatches_by_value() {
        let owned = "hi".to_owned();
        assert_eq!(App.print(Token::Word(Word(&owned))), "hi");
    }
}
