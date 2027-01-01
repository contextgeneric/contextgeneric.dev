//! `docs/tutorials/area-calculation/index.md`
//!
//! The page has plain Rust alone. `Color` is a type that the page names and does not show.

/// *Plain functions*.
mod plain_functions {
    pub fn rectangle_area(width: f64, height: f64) -> f64 {
        width * height
    }

    pub fn scaled_rectangle_area(width: f64, height: f64, scale_factor: f64) -> f64 {
        rectangle_area(width, height) * scale_factor * scale_factor
    }

    fn main() {}
}

/// *Methods on a struct*.
mod methods_on_a_struct {
    pub struct Rectangle {
        pub width: f64,
        pub height: f64,
        pub scale_factor: f64,
    }

    impl Rectangle {
        pub fn rectangle_area(&self) -> f64 {
            self.width * self.height
        }

        pub fn scaled_rectangle_area(&self) -> f64 {
            self.rectangle_area() * self.scale_factor * self.scale_factor
        }
    }

    pub struct Color;

    pub struct ComplexRectangle {
        pub width: f64,
        pub height: f64,
        pub scale_factor: f64,
        pub color: Color,
        pub pos_x: f64,
        pub pos_y: f64,
    }

    fn main() {}
}
