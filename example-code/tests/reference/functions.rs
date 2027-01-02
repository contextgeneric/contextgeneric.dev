//! Code from `docs/reference/functions/index.md`, the page of the group.

pub mod example {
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
    pub struct Rectangle {
        pub width: f64,
        pub height: f64,
        pub scale_factor: f64,
    }

    pub fn main() {
        let rectangle = Rectangle { width: 2.0, height: 3.0, scale_factor: 2.0 };

        println!("{}", rectangle.rectangle_area());
        println!("{}", rectangle.scaled_rectangle_area());
    }

    #[test]
    fn both_methods_exist() {
        main();
        let rectangle = Rectangle { width: 2.0, height: 3.0, scale_factor: 2.0 };
        assert_eq!(rectangle.rectangle_area().to_string(), "6");
        assert_eq!(rectangle.scaled_rectangle_area().to_string(), "24");
    }
}

pub mod functions_that_share_a_struct {
    use cgp::prelude::*;

    #[cgp_type]
    pub trait HasCurrencyType {
        type Currency;
    }

    #[cgp_module]
    #[use_type(HasCurrencyType.Currency)]
    pub mod prices {
        use super::HasCurrencyType;

        pub struct Price {
            pub currency: Currency,
            pub cents: u64,
        }

        pub fn with_tax(&self, #[implicit] tax_percent: u64, price: Price) -> Price {
            Price { cents: price.cents + price.cents * tax_percent / 100, ..price }
        }
    }

    use currency_type_provider::Currency;

    #[derive(HasField)]
    pub struct Shop {
        pub tax_percent: u64,
    }

    delegate_components! {
        Shop {
            type Currency = String;
        }
    }

    #[test]
    fn the_struct_has_the_type_of_the_context() {
        let price = Price::<Shop> { currency: "EUR".to_owned(), cents: 1000 };
        let price = Shop { tax_percent: 20 }.with_tax(price);
        assert_eq!((price.currency.as_str(), price.cents), ("EUR", 1200));
    }
}

pub mod rules_for_the_group {
    use super::example::{Rectangle, ScaledRectangleArea};

    fn check<Context: ScaledRectangleArea>() {}

    #[test]
    fn rectangle_can_scale() {
        check::<Rectangle>();
    }
}
