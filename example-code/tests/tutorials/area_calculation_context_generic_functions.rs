//! `docs/tutorials/area-calculation/context-generic-functions.md`
//!
//! The page builds one `src/main.rs` in steps, so each module below is that file as it stands at
//! the end of the part it names, assembled from the page's blocks. A test runs each `main`.

/// *The first function*.
mod the_first_function {
    use cgp::prelude::*;

    #[cgp_fn]
    pub fn rectangle_area(&self, #[implicit] width: f64, #[implicit] height: f64) -> f64 {
        width * height
    }

    #[derive(HasField)]
    pub struct PlainRectangle {
        pub width: f64,
        pub height: f64,
    }

    fn main() {
        let rectangle = PlainRectangle {
            width: 2.0,
            height: 3.0,
        };

        let area = rectangle.rectangle_area();
        assert_eq!(area, 6.0);
    }

    #[test]
    fn main_runs() {
        main();
    }
}

/// *Calling another function*.
mod calling_another_function {
    use cgp::prelude::*;

    #[cgp_fn]
    pub fn rectangle_area(&self, #[implicit] width: f64, #[implicit] height: f64) -> f64 {
        width * height
    }

    #[cgp_fn]
    #[uses(RectangleArea)]
    pub fn scaled_rectangle_area(&self, #[implicit] scale_factor: f64) -> f64 {
        self.rectangle_area() * scale_factor * scale_factor
    }

    #[derive(HasField)]
    pub struct PlainRectangle {
        pub width: f64,
        pub height: f64,
    }

    #[derive(HasField)]
    pub struct ScaledRectangle {
        pub scale_factor: f64,
        pub width: f64,
        pub height: f64,
    }

    fn main() {
        let rectangle = PlainRectangle {
            width: 2.0,
            height: 3.0,
        };

        let area = rectangle.rectangle_area();
        assert_eq!(area, 6.0);

        let rectangle = ScaledRectangle {
            scale_factor: 2.0,
            width: 3.0,
            height: 4.0,
        };

        let area = rectangle.rectangle_area();
        assert_eq!(area, 12.0);

        let scaled_area = rectangle.scaled_rectangle_area();
        assert_eq!(scaled_area, 48.0);
    }

    #[test]
    fn main_runs() {
        main();
    }
}

/// *A function without implicit arguments*, with a method for each struct.
mod a_method_for_each_struct {
    use cgp::prelude::*;

    #[cgp_fn]
    pub fn rectangle_area(&self, #[implicit] width: f64, #[implicit] height: f64) -> f64 {
        width * height
    }

    #[cgp_fn]
    #[uses(RectangleArea)]
    pub fn scaled_rectangle_area(&self, #[implicit] scale_factor: f64) -> f64 {
        self.rectangle_area() * scale_factor * scale_factor
    }

    #[derive(HasField)]
    pub struct PlainRectangle {
        pub width: f64,
        pub height: f64,
    }

    #[derive(HasField)]
    pub struct ScaledRectangle {
        pub scale_factor: f64,
        pub width: f64,
        pub height: f64,
    }

    impl PlainRectangle {
        pub fn print_rectangle_area(&self) {
            println!("The area of the rectangle is {}", self.rectangle_area());
        }
    }

    impl ScaledRectangle {
        pub fn print_rectangle_area(&self) {
            println!("The area of the rectangle is {}", self.rectangle_area());
        }
    }

    fn main() {
        let rectangle = ScaledRectangle {
            scale_factor: 2.0,
            width: 3.0,
            height: 4.0,
        };

        let area = rectangle.rectangle_area();
        assert_eq!(area, 12.0);

        let scaled_area = rectangle.scaled_rectangle_area();
        assert_eq!(scaled_area, 48.0);

        rectangle.print_rectangle_area();
    }

    #[test]
    fn main_runs() {
        main();
    }
}

/// *A function without implicit arguments*, with one function.
mod one_function_for_all {
    use cgp::prelude::*;

    #[cgp_fn]
    pub fn rectangle_area(&self, #[implicit] width: f64, #[implicit] height: f64) -> f64 {
        width * height
    }

    #[cgp_fn]
    #[uses(RectangleArea)]
    pub fn scaled_rectangle_area(&self, #[implicit] scale_factor: f64) -> f64 {
        self.rectangle_area() * scale_factor * scale_factor
    }

    #[cgp_fn]
    #[uses(RectangleArea)]
    pub fn print_rectangle_area(&self) {
        println!("The area of the rectangle is {}", self.rectangle_area());
    }

    #[derive(HasField)]
    pub struct PlainRectangle {
        pub width: f64,
        pub height: f64,
    }

    #[derive(HasField)]
    pub struct ScaledRectangle {
        pub scale_factor: f64,
        pub width: f64,
        pub height: f64,
    }

    fn main() {
        let rectangle = PlainRectangle {
            width: 2.0,
            height: 3.0,
        };

        let area = rectangle.rectangle_area();
        assert_eq!(area, 6.0);

        let rectangle = ScaledRectangle {
            scale_factor: 2.0,
            width: 3.0,
            height: 4.0,
        };

        let area = rectangle.rectangle_area();
        assert_eq!(area, 12.0);

        let scaled_area = rectangle.scaled_rectangle_area();
        assert_eq!(scaled_area, 48.0);

        rectangle.print_rectangle_area();
    }

    #[test]
    fn main_runs() {
        main();
    }
}

/// *How it works*: the plain Rust that the macros stand for.
mod how_it_works {
    pub trait RectangleArea {
        fn rectangle_area(&self) -> f64;
    }

    pub trait RectangleFields {
        fn width(&self) -> &f64;

        fn height(&self) -> &f64;
    }

    impl<Context> RectangleArea for Context
    where
        Self: RectangleFields,
    {
        fn rectangle_area(&self) -> f64 {
            let width = *self.width();
            let height = *self.height();

            width * height
        }
    }

    impl RectangleFields for PlainRectangle {
        fn width(&self) -> &f64 {
            &self.width
        }

        fn height(&self) -> &f64 {
            &self.height
        }
    }

    pub trait ScaledRectangleArea {
        fn scaled_rectangle_area(&self) -> f64;
    }

    pub trait ScaleFactorField {
        fn scale_factor(&self) -> &f64;
    }

    impl<Context> ScaledRectangleArea for Context
    where
        Self: RectangleArea + ScaleFactorField,
    {
        fn scaled_rectangle_area(&self) -> f64 {
            let scale_factor = *self.scale_factor();

            self.rectangle_area() * scale_factor * scale_factor
        }
    }

    pub struct PlainRectangle {
        pub width: f64,
        pub height: f64,
    }

    fn main() {
        let rectangle = PlainRectangle {
            width: 2.0,
            height: 3.0,
        };

        let area = rectangle.rectangle_area();
        assert_eq!(area, 6.0);
    }

    #[test]
    fn main_runs() {
        main();
    }
}

/// *Borrowed and owned arguments*.
mod borrowed_arguments {
    use cgp::prelude::*;

    #[cgp_fn]
    pub fn rectangle_area(&self, #[implicit] width: &f64, #[implicit] height: &f64) -> f64 {
        (*width) * (*height)
    }

    #[derive(HasField)]
    pub struct PlainRectangle {
        pub width: f64,
        pub height: f64,
    }

    fn main() {
        let rectangle = PlainRectangle {
            width: 2.0,
            height: 3.0,
        };

        let area = rectangle.rectangle_area();
        assert_eq!(area, 6.0);
    }

    #[test]
    fn main_runs() {
        main();
    }
}
