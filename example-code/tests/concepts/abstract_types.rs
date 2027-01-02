//! Code from `docs/concepts/abstract-types.md` — *Abstract types*.

/// The generic functions at the top of the page.
pub mod with_parameters {
    use core::ops::Mul;

    pub fn floor_area<Scalar>(width: Scalar, depth: Scalar) -> Scalar
    where
        Scalar: Copy + Mul<Output = Scalar>,
    {
        width * depth
    }

    pub fn carpet_cost<Scalar>(width: Scalar, depth: Scalar, price: Scalar) -> Scalar
    where
        Scalar: Copy + Mul<Output = Scalar>,
    {
        floor_area(width, depth) * price
    }

    #[test]
    fn the_functions_serve_both_types() {
        assert_eq!(carpet_cost(2.0_f64, 3.0, 4.0), 24.0);
        assert_eq!(carpet_cost(2.0_f32, 3.0, 4.0), 24.0);
    }
}

/// ## A type that belongs to the context, and ## Choosing the type in the wiring
pub mod a_type_that_belongs_to_the_context {
    use cgp::prelude::*;

    use core::ops::Mul;

    #[cgp_type]
    pub trait HasScalarType {
        type Scalar: Copy + Mul<Output = Self::Scalar>;
    }

    #[cgp_fn]
    #[use_type(HasScalarType.Scalar)]
    pub fn floor_area(&self, #[implicit] width: Scalar, #[implicit] depth: Scalar) -> Scalar {
        width * depth
    }

    #[cgp_fn]
    #[uses(FloorArea)]
    #[use_type(HasScalarType.Scalar)]
    pub fn carpet_cost(&self, #[implicit] price: Scalar) -> Scalar {
        self.floor_area() * price
    }

    #[cgp_component(OfferPrinter)]
    pub trait CanPrintOffer {
        fn print_offer(&self) -> String;
    }

    #[cgp_fn]
    #[uses(CanPrintOffer)]
    pub fn offer_letter(&self, customer: &str) -> String {
        format!("Dear {customer},\n{}", self.print_offer())
    }

    #[derive(HasField)]
    pub struct Shop {
        pub width: f64,
        pub depth: f64,
        pub price: f64,
    }

    delegate_components! {
        Shop {
            type scalar_type_provider::Scalar = f64;
        }
    }

    #[derive(HasField)]
    pub struct Device {
        pub width: f32,
        pub depth: f32,
        pub price: f32,
    }

    delegate_components! {
        Device {
            type scalar_type_provider::Scalar = f32;
        }
    }

    pub struct Calculator;

    impl HasScalarType for Calculator {
        type Scalar = f64;
    }

    pub fn square<Context: HasScalarType>(value: Context::Scalar) -> Context::Scalar {
        value * value
    }

    check_components! {
        Shop {
            ScalarTypeProviderComponent,
        }
    }

    check_components! {
        Device {
            ScalarTypeProviderComponent,
        }
    }

    #[test]
    fn each_context_computes_with_its_type() {
        let shop = Shop {
            width: 2.0,
            depth: 3.0,
            price: 4.0,
        };
        let device = Device {
            width: 2.0,
            depth: 3.0,
            price: 4.0,
        };

        assert_eq!(shop.carpet_cost(), 24.0_f64);
        assert_eq!(device.carpet_cost(), 24.0_f32);
        assert_eq!(square::<Calculator>(3.0), 9.0);
    }
}

/// ## One choice for a whole program, and ## The type in a field of the context
pub mod one_choice_for_a_whole_program {
    use cgp::prelude::*;

    #[cgp_type]
    #[prefix(@app.types in DefaultNamespace)]
    pub trait HasUserIdType {
        type UserId;
    }

    #[cgp_type]
    #[prefix(@app.types in DefaultNamespace)]
    pub trait HasQuantityType {
        type Quantity;
    }

    delegate_components! {
        new AppTypes {
            type user_id_type_provider::UserId = String;
            type quantity_type_provider::Quantity = u64;
        }
    }

    pub struct WebApp;

    delegate_components! {
        WebApp {
            namespace DefaultNamespace;

            @app.types: AppTypes,
        }
    }

    #[derive(HasField)]
    pub struct Warehouse {
        pub stock: <Warehouse as HasQuantityType>::Quantity,
        pub name: String,
    }

    delegate_components! {
        Warehouse {
            namespace DefaultNamespace;

            @app.types: AppTypes,
        }
    }

    check_components! {
        WebApp {
            [UserIdTypeProviderComponent, QuantityTypeProviderComponent],
        }
    }

    #[test]
    fn the_field_has_the_shared_type() {
        let warehouse = Warehouse {
            stock: 5_u64,
            name: "north".to_owned(),
        };

        assert_eq!(warehouse.stock, 5);
    }
}
