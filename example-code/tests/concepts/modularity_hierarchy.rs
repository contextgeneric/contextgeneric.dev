//! Code from `docs/concepts/modularity-hierarchy.md` — *Modularity Hierarchy*.

/// ## Tier 1: one implementation for matching types
pub mod tier_1 {
    pub trait CanEncode {
        fn encode(&self) -> Vec<u8>;
    }

    impl<Value: AsRef<[u8]>> CanEncode for Value {
        fn encode(&self) -> Vec<u8> {
            self.as_ref().to_vec()
        }
    }

    #[test]
    fn both_types_are_encoded_as_their_bytes() {
        assert_eq!("ab".to_owned().encode(), b"ab");
        assert_eq!(vec![1_u8, 2].encode(), [1, 2]);
    }
}

/// ## Tier 2: one implementation per type
pub mod tier_2 {
    pub trait CanEncode {
        fn encode(&self) -> Vec<u8>;
    }

    impl CanEncode for u32 {
        fn encode(&self) -> Vec<u8> {
            self.to_string().into_bytes()
        }
    }

    impl CanEncode for Vec<u8> {
        fn encode(&self) -> Vec<u8> {
            self.clone()
        }
    }

    #[test]
    fn each_type_has_its_body() {
        assert_eq!(23_u32.encode(), b"23");
        assert_eq!(vec![1_u8, 2].encode(), [1, 2]);
    }
}

/// ## Tier 3: one provider per wired type
pub mod tier_3 {
    use cgp::prelude::*;

    #[cgp_component(SelfEncoder)]
    pub trait CanEncodeSelf {
        fn encode(&self) -> Vec<u8>;
    }

    #[cgp_impl(new EncodeSelfAsText)]
    #[uses(core::fmt::Display)]
    impl SelfEncoder {
        fn encode(&self) -> Vec<u8> {
            self.to_string().into_bytes()
        }
    }

    #[cgp_impl(new EncodeSelfAsBytes)]
    #[uses(AsRef<[u8]>)]
    impl SelfEncoder {
        fn encode(&self) -> Vec<u8> {
            self.as_ref().to_vec()
        }
    }

    delegate_components! {
        String {
            SelfEncoderComponent: EncodeSelfAsText,
        }
    }

    check_components! {
        String {
            SelfEncoderComponent,
        }
    }

    #[cgp_component(StorageObjectFetcher)]
    pub trait CanFetchStorageObject {
        fn fetch_storage_object(&self, object_id: &str) -> anyhow::Result<Vec<u8>>;
    }

    #[cgp_impl(new FetchS3Object)]
    impl StorageObjectFetcher {
        // The page leaves this body out.
        fn fetch_storage_object(&self, _object_id: &str) -> anyhow::Result<Vec<u8>> {
            Ok(Vec::new())
        }
    }

    #[cgp_impl(new FetchLocalObject)]
    impl StorageObjectFetcher {
        // The page leaves this body out.
        fn fetch_storage_object(&self, _object_id: &str) -> anyhow::Result<Vec<u8>> {
            Ok(Vec::new())
        }
    }

    delegate_components! {
        App {
            StorageObjectFetcherComponent: FetchS3Object,
        }
    }

    delegate_components! {
        TestApp {
            StorageObjectFetcherComponent: FetchLocalObject,
        }
    }

    pub struct App;

    pub struct TestApp;

    check_components! {
        #[check_trait(CheckApp)]
        App {
            StorageObjectFetcherComponent,
        }

        #[check_trait(CheckTestApp)]
        TestApp {
            StorageObjectFetcherComponent,
        }
    }

    #[test]
    fn the_entry_chooses_the_provider() {
        assert_eq!(CanEncodeSelf::encode(&"ab".to_owned()), b"ab");
    }
}

/// ## Tier 4: one provider per target type, and ## Tier 5: an inner provider chosen locally
pub mod tiers_4_and_5 {
    use cgp::prelude::*;

    #[cgp_component(Encoder)]
    pub trait CanEncodeValue<Value> {
        fn encode(&self, value: &Value) -> Vec<u8>;
    }

    // The page names these providers and does not show them.
    #[cgp_impl(new EncodeAsText)]
    impl<Value: core::fmt::Display> Encoder<Value> {
        fn encode(&self, value: &Value) -> Vec<u8> {
            value.to_string().into_bytes()
        }
    }

    #[cgp_impl(new EncodeAsHex)]
    impl<Value: AsRef<[u8]>> Encoder<Value> {
        fn encode(&self, value: &Value) -> Vec<u8> {
            value
                .as_ref()
                .iter()
                .flat_map(|byte| format!("{byte:02x}").into_bytes())
                .collect()
        }
    }

    pub struct ApiServer;

    pub struct Firmware;

    pub struct App;

    delegate_components! {
        ApiServer {
            open EncoderComponent;

            @EncoderComponent.String: EncodeAsText,
        }
    }

    delegate_components! {
        Firmware {
            open EncoderComponent;

            @EncoderComponent.String: EncodeAsHex,
        }
    }

    use cgp::core::component::UseContext;

    pub struct EncodeVecWith<Inner = UseContext>(pub PhantomData<Inner>);

    #[cgp_impl(EncodeVecWith<Inner>)]
    #[use_provider(Inner: Encoder<Item>)]
    impl<Item, Inner> Encoder<Vec<Item>> {
        fn encode(&self, value: &Vec<Item>) -> Vec<u8> {
            value
                .iter()
                .flat_map(|item| Inner::encode(self, item))
                .collect()
        }
    }

    delegate_components! {
        App {
            open EncoderComponent;

            @EncoderComponent.u32: EncodeAsText,
            @EncoderComponent.Vec<u32>: EncodeVecWith,
            @EncoderComponent.Vec<Vec<u8>>: EncodeVecWith<EncodeAsHex>,
        }
    }

    check_components! {
        App {
            EncoderComponent: [u32, Vec<u32>, Vec<Vec<u8>>],
        }
    }

    #[test]
    fn each_application_encodes_a_string_in_its_way() {
        let text = "ab".to_owned();

        assert_eq!(ApiServer.encode(&text), b"ab");
        assert_eq!(Firmware.encode(&text), b"6162");
    }

    #[test]
    fn the_entry_chooses_the_inner_provider() {
        assert_eq!(App.encode(&vec![1_u32, 23]), b"123");
        assert_eq!(App.encode(&vec![vec![0xab_u8]]), b"ab");
    }
}
