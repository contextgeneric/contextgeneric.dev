//! Code from `docs/reference/fields/index.md`, the page of the group.

/// The example, with the assertion that the page shows, and the getter trait of ## Arguments and
/// getter traits.
pub mod example {
    use cgp::prelude::*;

    #[cgp_fn]
    pub fn describe(
        &self,
        #[implicit] name: &str,
        #[implicit] width: f64,
        #[implicit] height: f64,
    ) -> String {
        format!("{name}: {}", width * height)
    }

    #[derive(HasField)]
    pub struct Window {
        pub name: String,
        pub width: f64,
        pub height: f64,
    }

    #[cgp_auto_getter]
    pub trait HasName {
        fn name(&self) -> &str;
    }

    fn print_name<T: HasName>(value: &T) {
        println!("{}", value.name());
    }

    #[test]
    fn the_window_describes_itself() {
        let window = Window { name: "Kitchen".to_owned(), width: 2.0, height: 1.5 };

        assert_eq!(window.describe(), "Kitchen: 3");
        print_name(&window);
    }
}

/// The other reads of the table under ## Borrow, copy, and clone.
pub mod borrow_copy_and_clone {
    use cgp::core::field::impls::CloneField;
    use cgp::prelude::*;

    #[cgp_fn]
    pub fn reads(
        &self,
        #[implicit] tags: &Vec<String>,
        #[implicit] width: f64,
        #[implicit(CloneField)] name: String,
    ) -> String {
        format!("{name} {} {width}", tags.len())
    }

    #[derive(HasField)]
    pub struct Window {
        pub name: String,
        pub tags: Vec<String>,
        pub width: f64,
    }

    #[test]
    fn each_form_reads() {
        let window = Window { name: "Kitchen".to_owned(), tags: vec![], width: 2.0 };
        assert_eq!(window.reads(), "Kitchen 0 2");
    }
}
