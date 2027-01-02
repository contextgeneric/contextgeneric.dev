//! `docs/reference/handlers/components/handler.md`, *Spawning a handler*: the trait does not
//! promise `Send`.

use cgp::prelude::*;

use cgp::extra::handler::CanHandle;

pub fn spawn<App>(app: App)
where
    App: CanHandle<(), u64> + Send + Sync + 'static,
    App::Output: Send,
    App::Error: Send,
{
    tokio::spawn(async move {
        let _ = app.handle(PhantomData, 1).await;
    });
}

fn main() {}
