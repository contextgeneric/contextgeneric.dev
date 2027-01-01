//! Code from `docs/reference/extensible-data/index.md`, the page of the group.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/`.

/// ## Example.
pub mod example {
    use cgp::core::field::impls::CanBuildFrom;
    use cgp::core::field::traits::{BuildField, FinalizeBuild, HasBuilder};
    use cgp::prelude::*;

    #[derive(CgpData)]
    pub struct Person {
        pub first_name: String,
        pub last_name: String,
    }

    #[derive(CgpData)]
    pub struct Employee {
        pub employee_id: u64,
        pub first_name: String,
        pub last_name: String,
    }

    pub fn hire(person: Person, employee_id: u64) -> Employee {
        Employee::builder()
            .build_from(person)
            .build_field(PhantomData::<Symbol!("employee_id")>, employee_id)
            .finalize_build()
    }

    #[test]
    fn the_fields_move_by_name() {
        let person = Person {
            first_name: "Ada".to_owned(),
            last_name: "Lovelace".to_owned(),
        };
        let employee = hire(person, 7);

        assert_eq!(employee.employee_id, 7);
        assert_eq!(employee.first_name, "Ada");
        assert_eq!(employee.last_name, "Lovelace");
    }
}

/// ## Fields as a list.
pub mod fields_as_a_list {
    use cgp::core::field::impls::CanUpcast;
    use cgp::prelude::*;

    pub struct Circle {
        pub radius: f64,
    }

    pub struct Rectangle {
        pub width: f64,
        pub height: f64,
    }

    #[derive(CgpData)]
    pub enum RoundShape {
        Circle(Circle),
    }

    #[derive(CgpData)]
    pub enum Shape {
        Circle(Circle),
        Rectangle(Rectangle),
    }

    pub fn widen(shape: RoundShape) -> Shape {
        shape.upcast(PhantomData::<Shape>)
    }

    #[test]
    fn the_circle_stays_a_circle() {
        let shape = widen(RoundShape::Circle(Circle { radius: 2.0 }));

        assert!(matches!(shape, Shape::Circle(Circle { radius: 2.0 })));
    }
}
