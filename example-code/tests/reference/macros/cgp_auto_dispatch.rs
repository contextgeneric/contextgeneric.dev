//! Code from `docs/reference/enum-dispatch/cgp_auto_dispatch.md` — *`#[cgp_auto_dispatch]`*.
//!
//! The opening example is in `enum_dispatch.rs`, the code of the group page.

/// ## Forms
pub mod forms {
    use core::fmt::Display;

    use cgp::prelude::*;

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

    #[cgp_auto_dispatch]
    pub trait CanDescribe {
        type Unit: Display;

        fn unit(&self) -> Self::Unit;

        fn scale(&mut self, factor: f64);

        fn describe<Label: Display>(&self, label: Label) -> String;
    }

    impl CanDescribe for Circle {
        type Unit = &'static str;

        fn unit(&self) -> &'static str {
            "cm"
        }

        fn scale(&mut self, factor: f64) {
            self.radius *= factor;
        }

        fn describe<Label: Display>(&self, label: Label) -> String {
            format!("{label}: circle of {} {}", self.radius, self.unit())
        }
    }

    impl CanDescribe for Rectangle {
        type Unit = &'static str;

        fn unit(&self) -> &'static str {
            "cm"
        }

        fn scale(&mut self, factor: f64) {
            self.width *= factor;
            self.height *= factor;
        }

        fn describe<Label: Display>(&self, label: Label) -> String {
            format!("{label}: {} x {} {}", self.width, self.height, self.unit())
        }
    }

    #[test]
    fn each_method_dispatches() {
        let mut shape = AnyShape::Circle(Circle { radius: 1.0 });
        shape.scale(2.0);
        assert_eq!(shape.unit(), "cm");
        assert_eq!(shape.describe('a'), "a: circle of 2 cm");
    }
}

/// ## Forms: a by-value receiver, an async method, a generic trait, a supertrait, a default body,
/// and a `where` clause.
pub mod more_forms {
    use cgp::prelude::*;

    #[derive(CgpData, Clone)]
    pub enum Token {
        Word(Word),
        Number(Number),
    }

    #[derive(Clone)]
    pub struct Word(pub String);
    #[derive(Clone)]
    pub struct Number(pub u32);

    #[cgp_auto_dispatch]
    pub trait HasName {
        fn name(&self) -> String;
    }

    impl HasName for Word {
        fn name(&self) -> String {
            self.0.clone()
        }
    }

    impl HasName for Number {
        fn name(&self) -> String {
            self.0.to_string()
        }
    }

    #[cgp_auto_dispatch]
    pub trait CanRender<Prefix>: HasName
    where
        Self: Clone,
    {
        async fn render(&self, prefix: Prefix) -> String;

        fn into_text(self) -> String
        where
            Self: Sized,
        {
            self.name()
        }
    }

    impl CanRender<char> for Word {
        async fn render(&self, prefix: char) -> String {
            format!("{prefix}{}", self.0)
        }
    }

    impl CanRender<char> for Number {
        async fn render(&self, prefix: char) -> String {
            format!("{prefix}{}", self.0)
        }
    }

    #[test]
    fn every_listed_shape_dispatches() {
        let token = Token::Number(Number(7));
        assert_eq!(futures::executor::block_on(token.render('#')), "#7");
        assert_eq!(token.into_text(), "7");
    }
}

/// ## Errors: an enum that borrows, with a lifetime of the trait.
pub mod a_borrowing_enum {
    use cgp::prelude::*;

    #[cgp_auto_dispatch]
    pub trait HasLabel<'a> {
        fn label(&'a self) -> String;
    }

    #[derive(CgpData)]
    pub enum Tag<'t> {
        Name(Name<'t>),
    }

    pub struct Name<'t>(pub &'t str);

    impl<'a, 't> HasLabel<'a> for Name<'t> {
        fn label(&'a self) -> String {
            self.0.to_owned()
        }
    }

    fn show(text: &str) -> String {
        Tag::Name(Name(text)).label()
    }

    #[test]
    fn a_short_borrow_dispatches() {
        assert_eq!(show(&"hi".to_owned()), "hi");
    }
}

/// ## Errors: a payload of your own for a foreign type and for a variant without fields.
pub mod a_payload_of_your_own {
    use cgp::prelude::*;

    #[cgp_auto_dispatch]
    pub trait HasLength {
        fn length(&self) -> usize;
    }

    #[derive(CgpData)]
    pub enum Input {
        Text(Text),
        Empty(Empty),
    }

    pub struct Text(pub String);
    pub struct Empty;

    impl HasLength for Text {
        fn length(&self) -> usize {
            self.0.len()
        }
    }

    impl HasLength for Empty {
        fn length(&self) -> usize {
            0
        }
    }

    #[test]
    fn both_variants_dispatch() {
        assert_eq!(Input::Text(Text("abc".to_owned())).length(), 3);
        assert_eq!(Input::Empty(Empty).length(), 0);
    }
}
