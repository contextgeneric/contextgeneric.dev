//! Code from `docs/reference/namespaces/index.md`, the page of the group.

/// The example, with the two applications of *A table that applications join*.
pub mod example {
    use cgp::prelude::*;

    #[cgp_component(TaxCalculator)]
    #[prefix(@shop.price in DefaultNamespace)]
    pub trait CanCalculateTax {
        fn tax(&self, cents: u64) -> u64;
    }

    #[cgp_component(DiscountCalculator)]
    #[prefix(@shop.price in DefaultNamespace)]
    pub trait CanCalculateDiscount {
        fn discount(&self, cents: u64) -> u64;
    }

    #[cgp_component(PriceFormatter)]
    #[prefix(@shop.text in DefaultNamespace)]
    pub trait CanFormatPrice {
        fn format_price(&self, cents: u64) -> String;
    }

    pub struct StandardPrices;

    #[cgp_impl(StandardPrices)]
    impl TaxCalculator {
        fn tax(&self, cents: u64) -> u64 {
            cents / 5
        }
    }

    #[cgp_impl(StandardPrices)]
    impl DiscountCalculator {
        fn discount(&self, _cents: u64) -> u64 {
            0
        }
    }

    #[cgp_impl(new FormatEuro)]
    impl PriceFormatter {
        fn format_price(&self, cents: u64) -> String {
            format!("{}.{:02} €", cents / 100, cents % 100)
        }
    }

    pub struct WebShop;

    delegate_components! {
        WebShop {
            namespace DefaultNamespace;

            @shop.price: StandardPrices,
            @shop.text: FormatEuro,
        }
    }

    cgp_namespace! {
        new ShopNamespace: DefaultNamespace {
            @shop.text: FormatEuro,
        }
    }

    pub struct SalePrices;

    #[cgp_impl(SalePrices)]
    impl TaxCalculator {
        fn tax(&self, cents: u64) -> u64 {
            cents / 5
        }
    }

    #[cgp_impl(SalePrices)]
    impl DiscountCalculator {
        fn discount(&self, cents: u64) -> u64 {
            cents / 10
        }
    }

    pub struct Kiosk;

    delegate_components! {
        Kiosk {
            namespace ShopNamespace;

            @shop.price: StandardPrices,
        }
    }

    pub struct Outlet;

    delegate_components! {
        Outlet {
            namespace ShopNamespace;

            @shop.price: SalePrices,
        }
    }

    check_components! {
        WebShop {
            TaxCalculatorComponent,
            DiscountCalculatorComponent,
            PriceFormatterComponent,
        }
    }

    check_components! {
        Kiosk {
            TaxCalculatorComponent,
            DiscountCalculatorComponent,
            PriceFormatterComponent,
        }
    }

    check_components! {
        Outlet {
            TaxCalculatorComponent,
            DiscountCalculatorComponent,
            PriceFormatterComponent,
        }
    }

    #[test]
    fn the_web_shop_has_its_prices() {
        assert_eq!(WebShop.tax(1000), 200);
        assert_eq!(WebShop.discount(1000), 0);
        assert_eq!(WebShop.format_price(1999), "19.99 €");
    }

    #[test]
    fn the_other_shops_share_the_format() {
        assert_eq!(Kiosk.discount(1000), 0);
        assert_eq!(Outlet.discount(1000), 100);
        assert_eq!(Outlet.format_price(1999), "19.99 €");
    }
}

/// ## Rules for the group: a shared table behind a path, with names and with paths as its keys.
pub mod shared_tables {
    use cgp::prelude::*;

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

    delegate_components! {
        new NamedComponents {
            GreeterComponent: GreetHello,
        }
    }

    delegate_components! {
        new PathComponents {
            namespace DefaultNamespace;

            @app.GreeterComponent: GreetHello,
        }
    }

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @app: NamedComponents,
        }
    }

    check_components! {
        App {
            GreeterComponent,
        }
    }

    pub struct Other;

    delegate_components! {
        Other {
            namespace DefaultNamespace;

            @app: PathComponents,
        }
    }

    check_components! {
        Other {
            GreeterComponent,
        }
    }
}
