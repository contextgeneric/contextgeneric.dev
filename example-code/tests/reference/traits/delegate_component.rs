//! Code from `docs/reference/wiring/delegate_component.md` — *`DelegateComponent`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/traits/`.

/// The example at the top of the page.
pub mod example {
    use cgp::core::component::DelegateComponent;
    use cgp::prelude::*;

    pub struct Rectangle;
    pub struct Circle;

    pub struct RectangleArea;
    pub struct CircleArea;

    delegate_components! {
        new AreaComponents {
            Rectangle: RectangleArea,
            Circle: CircleArea,
        }
    }

    pub fn area_provider<Shape>()
    -> PhantomData<<AreaComponents as DelegateComponent<Shape>>::Delegate>
    where
        AreaComponents: DelegateComponent<Shape>,
    {
        PhantomData
    }

    #[test]
    fn each_read_gives_the_entry() {
        let _: PhantomData<RectangleArea> = area_provider::<Rectangle>();
        let _: PhantomData<CircleArea> = area_provider::<Circle>();
    }
}

/// ## Expansion: the entry by hand, for a table without components.
pub mod expansion {
    use cgp::core::component::DelegateComponent;

    pub struct Rectangle;

    pub struct RectangleArea;

    pub struct AreaComponents;

    impl DelegateComponent<Rectangle> for AreaComponents {
        type Delegate = RectangleArea;
    }
}
