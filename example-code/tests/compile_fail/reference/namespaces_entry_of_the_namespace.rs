//! `docs/reference/namespaces/index.md`, *Entries are final*: the namespace has an entry for
//! the path.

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

cgp_namespace! {
    new ShopNamespace: DefaultNamespace {
        @shop.text: FormatEuro,
    }
}

#[cgp_impl(new FormatCents)]
impl PriceFormatter {
    fn format_price(&self, cents: u64) -> String {
        format!("{cents} cents")
    }
}

pub struct Market;

delegate_components! {
    Market {
        namespace ShopNamespace;

        @shop.price: StandardPrices,
        @shop.text: FormatCents,
    }
}

fn main() {}
