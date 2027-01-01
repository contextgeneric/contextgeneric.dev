//! Code from `docs/reference/wiring/use_context.md` — *`UseContext`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/providers/`.

/// The example at the top of the page, with its check and the other argument of the wrapper.
pub mod example {
    use cgp::core::component::UseContext;
    use cgp::prelude::*;

    #[cgp_component(Encoder)]
    pub trait CanEncode<Value> {
        fn encode(&self, value: &Value) -> String;
    }

    #[cgp_impl(new EncodeNumber)]
    impl Encoder<u32> {
        fn encode(&self, value: &u32) -> String {
            value.to_string()
        }
    }

    pub struct EncodeList<ItemEncoder = UseContext>(pub PhantomData<ItemEncoder>);

    #[cgp_impl(EncodeList<ItemEncoder>)]
    #[use_provider(ItemEncoder: Encoder<Item>)]
    impl<Item, ItemEncoder> Encoder<Vec<Item>> {
        fn encode(&self, items: &Vec<Item>) -> String {
            let items: Vec<String> = items
                .iter()
                .map(|item| ItemEncoder::encode(self, item))
                .collect();

            format!("[{}]", items.join(","))
        }
    }

    pub struct App;

    delegate_components! {
        App {
            open EncoderComponent;

            @EncoderComponent.u32: EncodeNumber,
            @EncoderComponent.<Item> Vec<Item>: EncodeList,
        }
    }

    check_components! {
        App {
            EncoderComponent: [u32, Vec<u32>, Vec<Vec<u32>>],
        }
    }

    #[cgp_impl(new EncodeStars)]
    impl Encoder<u32> {
        fn encode(&self, _value: &u32) -> String {
            "*".to_owned()
        }
    }

    pub struct Hidden;

    delegate_components! {
        Hidden {
            open EncoderComponent;

            @EncoderComponent.u32: EncodeNumber,
            @EncoderComponent.Vec<u32>: EncodeList<EncodeStars>,
        }
    }

    #[test]
    fn the_items_go_back_to_the_context() {
        assert_eq!(App.encode(&vec![1, 2]), "[1,2]");
        assert_eq!(App.encode(&vec![vec![1, 2], vec![3]]), "[[1,2],[3]]");
    }

    #[test]
    fn a_named_encoder_ignores_the_entry_of_the_context() {
        assert_eq!(Hidden.encode(&vec![1, 2]), "[*,*]");
    }
}
