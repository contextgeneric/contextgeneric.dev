//! Code from `docs/reference/components/async_trait.md` — *`#[async_trait]`*.

/// The example at the top of the page, with a provider that returns a future, from ## Forms.
#[deny(async_fn_in_trait)]
pub mod example {
    use std::io;

    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowError;

    #[async_trait]
    #[cgp_component(StorageObjectFetcher)]
    #[use_type(HasErrorType.Error)]
    pub trait CanFetchStorageObject {
        async fn fetch_storage_object(&self, object_id: &str) -> Result<Vec<u8>, Error>;
    }

    #[cgp_impl(new FetchLocalObject)]
    #[handle_error]
    impl StorageObjectFetcher {
        async fn fetch_storage_object(
            &self,
            #[implicit] local_dir: &str,
            object_id: &str,
        ) -> Result<Vec<u8>, Error> {
            tokio::fs::read(format!("{local_dir}/{object_id}")).await.raise_error::<io::Error>()
        }
    }

    #[derive(HasField)]
    pub struct App {
        pub local_dir: String,
    }

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            StorageObjectFetcherComponent: FetchLocalObject,
        }
    }

    check_components! {
        App {
            StorageObjectFetcherComponent,
        }
    }

    #[tokio::test]
    async fn a_missing_object_is_an_error() {
        let app = App { local_dir: "/nonexistent".to_owned() };
        assert!(app.fetch_storage_object("a").await.is_err());
    }
}

/// ## Forms: the place beside each macro.
#[deny(async_fn_in_trait)]
pub mod forms {
    use cgp::prelude::*;

    #[cgp_fn]
    #[async_trait]
    pub async fn load_greeting(&self, #[implicit] name: &str) -> String {
        format!("Hello, {name}!")
    }

    #[cgp_component(Counter)]
    #[async_trait]
    pub trait CanCount {
        async fn count(&self) -> u32;
    }

    #[cgp_impl(new CountOne)]
    impl Counter {
        fn count(&self) -> impl Future<Output = u32> {
            async { 1 }
        }
    }

    #[cgp_module]
    #[async_trait]
    pub mod timers {
        use cgp::prelude::*;

        pub async fn wait(&self) -> u32 {
            3
        }
    }
}

/// ## Expansion, whose listing was compared with `cargo cgp expand`.
pub mod expansion {
    use cgp::prelude::*;

    #[async_trait]
    pub trait CanFetch {
        async fn fetch(&self, id: &str) -> Vec<u8>;
    }
}
