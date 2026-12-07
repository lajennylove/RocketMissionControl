//! Compiles the documentation views into Rust, so a release build renders them
//! without a template interpreter. The generated module is included in `views.rs`.

fn main() {
    const PAGE: &str = "crate::nav::DocPage";
    propel_compiler::build::Views::new("resources/views")
        .view("home", PAGE)
        .view("docs.install", PAGE)
        .view("docs.admin", PAGE)
        .view("docs.writing", PAGE)
        .view("docs.media", PAGE)
        .view("docs.users", PAGE)
        .view("docs.settings", PAGE)
        .view("docs.themes", PAGE)
        .view("docs.template_hierarchy", PAGE)
        .view("docs.theme_supports", PAGE)
        .view("docs.child_themes", PAGE)
        .view("docs.plugins", PAGE)
        .view("docs.plugin_manifest", PAGE)
        .view("docs.plugin_api", PAGE)
        .view("docs.plugin_migrations", PAGE)
        .view("docs.hooks", PAGE)
        .view("docs.rest_api", PAGE)
        .view("errors.not_found", PAGE)
        .build();
}
