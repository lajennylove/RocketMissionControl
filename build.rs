//! Compiles the documentation views into Rust, so a release build renders them
//! without a template interpreter. The generated module is included in `views.rs`.

fn main() {
    const PAGE: &str = "crate::nav::DocPage";
    propel_compiler::build::Views::new("resources/views")
        .view("home", PAGE)
        .view("errors.not_found", PAGE)
        .build();
}
