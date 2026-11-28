pub trait HasError {
    type Error;

    fn fail(&self) -> Self::Error;
}

// error[E0191]: the value of the associated type `Error` in `HasError` must be specified
fn takes(_: &dyn HasError) {}

fn takes_fixed(_: &dyn HasError<Error = String>) {}

fn main() {}
