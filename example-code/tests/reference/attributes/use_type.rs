//! Code from `docs/reference/abstract-types/use_type.md` — *`#[use_type]`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/attributes/`.

/// The example at the top of the page, and the provider of ### A fixed type.
pub mod example_and_a_fixed_type {
    use cgp::prelude::*;

    #[cgp_component(Loader)]
    #[use_type(HasErrorType.Error)]
    pub trait CanLoad {
        fn load(&self, path: &str) -> Result<String, Error>;
    }

    #[cgp_impl(new LoadFile)]
    #[use_type(HasErrorType.{Error = anyhow::Error})]
    impl Loader {
        fn load(&self, path: &str) -> Result<String, Error> {
            Ok(std::fs::read_to_string(path)?)
        }
    }

    pub struct App;

    delegate_components! {
        App {
            type cgp::core::error::error_type_provider::Error = anyhow::Error;

            LoaderComponent: LoadFile,
        }
    }

    check_components! {
        App {
            LoaderComponent,
        }
    }

    #[test]
    fn the_error_is_that_of_anyhow() {
        let error: anyhow::Error = App.load("no such file").unwrap_err();
        assert!(error.is::<std::io::Error>());
    }
}

/// ## Forms: each row of the table but `open`, several imports, and the imports that depend on each
/// other.
pub mod forms {
    use cgp::prelude::*;

    #[cgp_type]
    pub trait HasScalarType {
        type Scalar;
    }

    pub mod errors {
        pub use cgp::prelude::HasErrorType;
    }

    #[cgp_type]
    pub trait HasUserIdType {
        type UserId;
    }

    pub trait HasFooType<T> {
        type Foo;
        type Bar;
    }

    pub struct X;
    pub struct Y;

    #[cgp_type]
    pub trait HasPasswordType {
        type Password;
    }

    #[cgp_type]
    pub trait HasHashedPasswordType {
        type HashedPassword;
    }

    #[cgp_type]
    pub trait HasDbType {
        type Db;
    }

    pub trait HasPoolType<Db> {
        type Pool;
    }

    #[cgp_type]
    pub trait HasTransactionType {
        type Transaction;
    }

    pub struct Tx<Db>(pub Db);

    #[cgp_fn]
    #[use_type(errors::HasErrorType.Error)]
    pub fn by_path(&self, error: Error) -> Error {
        error
    }

    #[cgp_fn]
    #[use_type(HasFooType<X>.Foo)]
    pub fn with_an_argument(&self, foo: Foo) -> Foo {
        foo
    }

    #[cgp_fn]
    #[use_type(HasFooType<X>.{Foo, Bar})]
    pub fn two_types(&self, foo: Foo, bar: Bar) -> (Foo, Bar) {
        (foo, bar)
    }

    #[cgp_fn]
    #[use_type(HasFooType<X>.{Foo as MyFoo})]
    pub fn renamed(&self, foo: MyFoo) -> MyFoo {
        foo
    }

    #[cgp_fn]
    #[use_type(HasFooType<X>.{Foo as FooX}, HasFooType<Y>.{Foo as FooY})]
    pub fn two_traits(&self, x: FooX, y: FooY) -> (FooX, FooY) {
        (x, y)
    }

    #[cgp_fn]
    #[use_type(HasScalarType.{Scalar = f64})]
    pub fn fixed(&self) -> Scalar {
        1.5
    }

    #[cgp_fn]
    #[use_type(HasUserIdType.UserId, HasErrorType.Error)]
    pub fn two_imports(&self, user: UserId) -> Result<UserId, Error> {
        Ok(user)
    }

    #[cgp_fn]
    #[use_type(HasScalarType.{})]
    pub fn bound_only(&self, scalar: <Self as HasScalarType>::Scalar) -> Self::Scalar {
        scalar
    }

    #[cgp_fn]
    #[use_type(HasDbType.Db, HasPoolType<Db>.Pool)]
    pub fn pool(&self, pool: Pool) -> Pool {
        pool
    }

    #[cgp_fn]
    #[use_type(HasPoolType<Db>.{Pool as Reversed}, HasDbType.Db)]
    pub fn pool_reversed(&self, pool: Reversed) -> Reversed {
        pool
    }

    #[cgp_fn]
    #[use_type(HasDbType.Db, HasTransactionType.{Transaction = Tx<Db>})]
    pub fn begin(&self, db: Db) -> Transaction {
        Tx(db)
    }

    #[cgp_fn]
    #[use_type(HasPasswordType.Password, HasHashedPasswordType.{HashedPassword = Password})]
    pub fn hash(&self, password: Password) -> HashedPassword {
        password
    }

    pub struct App;

    delegate_components! {
        App {
            type scalar_type_provider::Scalar = f64;
            type cgp::core::error::error_type_provider::Error = anyhow::Error;
            type user_id_type_provider::UserId = u64;
            type password_type_provider::Password = String;
            type hashed_password_type_provider::HashedPassword = String;
            type db_type_provider::Db = u8;
            type transaction_type_provider::Transaction = Tx<u8>;
        }
    }

    impl<T> HasFooType<T> for App {
        type Foo = u32;
        type Bar = bool;
    }

    impl HasPoolType<u8> for App {
        type Pool = &'static str;
    }

    #[test]
    fn every_form_resolves() {
        assert_eq!(App.by_path(anyhow::anyhow!("e")).to_string(), "e");
        assert_eq!(App.with_an_argument(3), 3);
        assert_eq!(App.two_types(1, true), (1, true));
        assert_eq!(App.renamed(4), 4);
        assert_eq!(App.two_traits(1, 2), (1, 2));
        assert_eq!(App.fixed(), 1.5);
        assert_eq!(App.two_imports(7).unwrap(), 7);
        assert_eq!(App.bound_only(2.5), 2.5);
        assert_eq!(App.pool("main"), "main");
        assert_eq!(App.pool_reversed("main"), "main");
        assert_eq!(App.begin(4).0, 4);
        assert_eq!(App.hash("pw".to_owned()), "pw");
    }
}

/// ### Where the name works: each row of the table, and the forms for the last three.
pub mod where_the_name_works {
    use cgp::prelude::*;

    #[cgp_type]
    pub trait HasScalarType {
        type Scalar: Copy + Default;
    }

    pub trait IsPool {
        type Conn;
    }

    #[cgp_type]
    pub trait HasPoolType {
        type Pool: IsPool;
    }

    pub struct Marker;

    #[cgp_type]
    pub trait HasMarkerType {
        type Marker;
    }

    #[cgp_component(ErrorParser)]
    pub trait CanParseError<Error> {
        fn parse_error(&self, error: Error) -> Error;
    }

    #[cgp_impl(new ReturnSame)]
    #[use_type(HasErrorType.Error)]
    impl ErrorParser<Error> {
        fn parse_error(&self, error: Error) -> Error {
            error
        }
    }

    #[cgp_fn]
    #[use_type(HasScalarType.Scalar)]
    pub fn types(&self, scalars: Vec<Scalar>) -> Vec<Scalar>
    where
        Scalar: Copy,
    {
        let zero: Scalar = Scalar::default();
        let _in_a_macro = vec![<<Self as HasScalarType>::Scalar>::default()];
        let mut scalars = scalars;
        scalars.push(zero);
        scalars
    }

    #[cgp_fn]
    #[uses(Into<Scalar>)]
    #[use_type(HasScalarType.Scalar)]
    pub fn scalar(self) -> Scalar {
        self.into()
    }

    #[cgp_fn]
    #[use_type(HasPoolType.Pool, IsPool.Conn in Pool)]
    pub fn connection(&self, conn: Conn) -> <Pool as IsPool>::Conn {
        conn
    }

    #[cgp_fn]
    #[use_type(HasMarkerType.Marker)]
    pub fn keep_marker(&self, typed: Marker) -> Marker {
        let _marker = Marker;
        typed
    }

    #[cgp_component(Parser)]
    #[use_type(HasErrorType.Error)]
    pub trait CanParse {
        type Output;

        fn parse(&self, input: &str) -> Result<Self::Output, Error>;
    }

    #[derive(Clone, Copy)]
    pub struct App;

    impl IsPool for u8 {
        type Conn = &'static str;
    }

    impl From<App> for f64 {
        fn from(_: App) -> Self {
            2.0
        }
    }

    delegate_components! {
        App {
            type scalar_type_provider::Scalar = f64;
            type pool_type_provider::Pool = u8;
            type marker_type_provider::Marker = u16;
            type cgp::core::error::error_type_provider::Error = anyhow::Error;

            ErrorParserComponent: ReturnSame,
        }
    }

    check_components! {
        App {
            ErrorParserComponent: anyhow::Error,
        }
    }

    #[test]
    fn each_position_has_the_type() {
        assert_eq!(App.types(vec![1.0]), [1.0, 0.0]);
        assert_eq!(App.scalar(), 2.0);
        assert_eq!(App.connection("c"), "c");
        assert_eq!(App.keep_marker(9), 9);
    }
}

/// ### A type of another context, with the generic caller.
pub mod a_type_of_another_context {
    use core::ops::Mul;

    use cgp::prelude::*;

    #[cgp_type]
    pub trait HasScalarType {
        type Scalar;
    }

    #[cgp_fn]
    #[use_type(HasScalarType.Scalar in Types)]
    pub fn scaled<Types>(&self, #[implicit] factor: Scalar, value: Scalar) -> Scalar
    where
        Scalar: Mul<Output = Scalar>,
    {
        factor * value
    }

    pub fn double<Context, Types>(context: &Context, value: Types::Scalar) -> Types::Scalar
    where
        Context: Scaled<Types>,
        Types: HasScalarType,
    {
        context.scaled(value)
    }

    pub struct Numbers;

    delegate_components! {
        Numbers {
            type scalar_type_provider::Scalar = f64;
        }
    }

    #[derive(HasField)]
    pub struct App {
        pub factor: f64,
    }

    #[test]
    fn the_scalar_is_that_of_numbers() {
        assert_eq!(double::<App, Numbers>(&App { factor: 2.0 }, 1.5), 3.0);
    }
}

/// ## Expansion, whose listing was compared with `cargo cgp expand`.
pub mod expansion {
    use core::ops::Mul;

    use cgp::prelude::*;

    #[cgp_type]
    pub trait HasScalarType {
        type Scalar: Copy;
    }

    #[cgp_fn]
    #[use_type(HasScalarType.Scalar)]
    pub fn scaled_width(&self, #[implicit] width: Scalar, factor: Scalar) -> Scalar
    where
        Scalar: Mul<Output = Scalar>,
    {
        width * factor
    }
}

/// ## Errors: a parameter with the name of the import compiles, and is not used.
pub mod a_parameter_with_the_name {
    use cgp::prelude::*;

    #[cgp_component(Reporter)]
    #[use_type(HasErrorType.Error)]
    pub trait CanReport<Error> {
        fn report(&self, error: Error);
    }

    pub fn takes_the_error_of_the_context<App>(app: &App, error: App::Error)
    where
        App: CanReport<u8>,
    {
        app.report(error)
    }
}
