//! Code from `docs/reference/fields/implicit.md` — *`#[implicit]`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/attributes/`.

/// The example at the top of the page.
pub mod example {
    use cgp::prelude::*;

    #[cgp_fn]
    pub fn rectangle_area(&self, #[implicit] width: f64, #[implicit] height: f64) -> f64 {
        width * height
    }

    #[derive(HasField)]
    pub struct Rectangle {
        pub width: f64,
        pub height: f64,
    }

    #[test]
    fn the_fields_are_read() {
        assert_eq!(Rectangle { width: 2.0, height: 3.0 }.rectangle_area(), 6.0);
    }
}

/// ### The type of the argument: each row of the table, and the alias.
pub mod the_type_of_the_argument {
    use std::borrow::Cow;

    use cgp::core::field::types::MRef;
    use cgp::prelude::*;

    type Label = &'static str;

    #[cgp_fn]
    pub fn shared_reads(
        &self,
        #[implicit] size: (u8, u8),
        #[implicit] owner: &String,
        #[implicit] name: &str,
        #[implicit] title: &str,
        #[implicit] tags: &[u8],
        #[implicit] code: &[u8],
        #[implicit] limit: Option<&u8>,
        #[implicit] nickname: Option<&str>,
        #[implicit] note: MRef<'_, String>,
        #[implicit] label: Label,
        #[implicit] r#type: &str,
    ) -> String {
        let sizes = (size.0, tags.len(), code.len());
        format!("{owner} {name} {title} {sizes:?} {limit:?} {nickname:?} {} {label} {type}", *note)
    }

    #[cgp_fn]
    pub fn rename(&mut self, #[implicit] owner: &mut String) {
        owner.push('!');
    }

    #[cgp_fn]
    pub fn shout(&mut self, #[implicit] name: &mut str) {
        name.make_ascii_uppercase();
    }

    #[cgp_fn]
    pub fn clear_tags(&mut self, #[implicit] tags: &mut [u8]) {
        tags.fill(0);
    }

    #[cgp_fn]
    pub fn raise_limit(&mut self, #[implicit] limit: Option<&mut u8>) {
        if let Some(limit) = limit {
            *limit += 1;
        }
    }

    #[cgp_fn]
    pub fn shout_note(&mut self, #[implicit] remark: Option<&mut str>) {
        if let Some(remark) = remark {
            remark.make_ascii_uppercase();
        }
    }

    #[derive(HasField)]
    pub struct Item {
        pub size: (u8, u8),
        pub owner: String,
        pub name: Box<str>,
        pub title: Cow<'static, str>,
        pub tags: Vec<u8>,
        pub code: [u8; 3],
        pub limit: Option<u8>,
        pub nickname: Option<Box<str>>,
        pub note: String,
        pub remark: Option<String>,
        pub label: &'static str,
        pub r#type: String,
    }

    #[test]
    fn every_form_reads_its_field() {
        let mut item = Item {
            size: (1, 2),
            owner: "Ada".to_owned(),
            name: "desk".into(),
            title: "Desk".into(),
            tags: vec![1, 2],
            code: [0; 3],
            limit: Some(4),
            nickname: None,
            note: "new".to_owned(),
            remark: Some("ok".to_owned()),
            label: "A",
            r#type: "wood".to_owned(),
        };
        assert_eq!(item.shared_reads(), "Ada desk Desk (1, 2, 3) Some(4) None new A wood");

        item.rename();
        item.shout();
        item.clear_tags();
        item.raise_limit();
        item.shout_note();
        assert_eq!((&*item.owner, &*item.name, &*item.tags), ("Ada!", "DESK", &[0, 0][..]));
        assert_eq!((item.limit, item.remark.as_deref()), (Some(5), Some("OK")));
    }
}

/// ### Getters, with the two getters in one another that the page names.
pub mod getters {
    use cgp::core::field::impls::{CloneField, UseField};
    use cgp::prelude::*;

    #[cgp_fn]
    pub fn greeting(
        &self,
        #[implicit(CloneField)] title: String,
        #[implicit(UseField<Symbol!("first_name")>)] name: &String,
    ) -> String {
        title + " " + name
    }

    use cgp::core::field::impls::CopyField;

    #[cgp_fn]
    pub fn age_next_year(
        &self,
        #[implicit(CopyField<UseField<Symbol!("age_in_years")>>)] age: u8,
    ) -> u8 {
        age + 1
    }

    #[derive(HasField)]
    pub struct Person {
        pub title: String,
        pub first_name: String,
        pub age_in_years: u8,
    }

    #[test]
    fn the_getters_read() {
        let person =
            Person { title: "Dr.".to_owned(), first_name: "Ada".to_owned(), age_in_years: 36 };
        assert_eq!(person.greeting(), "Dr. Ada");
        assert_eq!(person.age_next_year(), 37);
    }
}

/// ### A field of another argument, in its three forms.
pub mod a_field_of_another_argument {
    use std::sync::Arc;

    use cgp::prelude::*;

    #[cgp_type]
    pub trait HasUserIdType {
        type UserId;
    }

    #[cgp_fn]
    #[use_type(HasUserIdType.UserId)]
    pub fn is_recipient<Request>(
        &self,
        user: &UserId,
        request: &Request,
        #[implicit(in request)] recipient: &UserId,
    ) -> bool
    where
        UserId: PartialEq,
    {
        user == recipient
    }

    #[cgp_fn]
    pub fn host_of<'a, Config>(
        &self,
        config: &'a Config,
        #[implicit(in config)] host: &String,
    ) -> &'a String {
        host
    }

    // The form without `&self`, and a pointer as the source.
    #[cgp_fn]
    pub fn host_length<Config>(config: Arc<Config>, #[implicit(in config)] host: &str) -> usize {
        host.len()
    }

    // A chain of two implicit arguments.
    #[cgp_fn]
    #[impl_generics(Config)]
    pub fn own_host(
        &self,
        #[implicit] config: &Config,
        #[implicit(in config)] host: &str,
    ) -> String {
        host.to_owned()
    }

    #[derive(HasField)]
    pub struct Transfer {
        pub recipient: u64,
    }

    #[derive(HasField)]
    pub struct Config {
        pub host: String,
    }

    #[derive(HasField)]
    pub struct App {
        pub config: Config,
    }

    impl HasUserIdType for App {
        type UserId = u64;
    }

    // The bound with the lifetime of the result.
    pub fn needs_host_of()
    where
        App: for<'a> HostOf<'a, Config>,
    {
    }

    #[test]
    fn the_fields_of_the_arguments_are_read() {
        let app = App { config: Config { host: "localhost".to_owned() } };
        assert!(app.is_recipient(&7, &Transfer { recipient: 7 }));
        assert_eq!(app.host_of(&app.config), "localhost");
        assert_eq!(app.own_host(), "localhost");
        assert_eq!(App::host_length(Arc::new(Config { host: "abc".to_owned() })), 3);
    }
}

/// ### Rules: two fields of one name, and an argument that hides an earlier one.
pub mod two_fields_of_one_name {
    use cgp::core::field::impls::UseField;
    use cgp::prelude::*;

    #[cgp_fn]
    pub fn both_names<User>(
        &self,
        user: &User,
        #[implicit] name: &str,
        #[implicit(UseField<Symbol!("name")> in user)] user_name: &String,
    ) -> String {
        format!("{name} {user_name}")
    }

    #[cgp_fn]
    #[allow(unused_variables)]
    pub fn later_name<User>(
        &self,
        user: &User,
        #[implicit] name: &str,
        #[implicit(in user)] name: &str,
    ) -> String {
        name.to_owned()
    }

    #[derive(HasField)]
    pub struct User {
        pub name: String,
    }

    #[derive(HasField)]
    pub struct App {
        pub name: String,
    }

    #[test]
    fn the_later_argument_hides_the_earlier_one() {
        let app = App { name: "shop".to_owned() };
        let user = User { name: "Ada".to_owned() };

        assert_eq!(app.both_names(&user), "shop Ada");
        assert_eq!(app.later_name(&user), "Ada");
    }
}

/// ## Expansion, whose listing was compared with `cargo cgp expand`.
pub mod expansion {
    use cgp::prelude::*;

    #[cgp_fn]
    pub fn log_line<Request>(
        &self,
        request: &Request,
        #[implicit] prefix: &str,
        #[implicit] level: u8,
        #[implicit(in request)] path: &String,
    ) -> String {
        format!("{prefix} {level} {path}")
    }
}
