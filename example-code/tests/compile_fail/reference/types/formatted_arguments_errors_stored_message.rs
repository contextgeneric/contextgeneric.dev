use cgp::prelude::*;

#[cgp_fn]
#[uses(for<'a> CanRaiseError<FormattedArguments<'a>>)]
#[use_type(HasErrorType.Error)]
pub fn open_file(&self, file: &str) -> Result<(), Error> {
    let message = FormattedArguments::new(format_args!("cannot open {file}"));
    Err(Self::raise_error(message))
}

fn main() {}
