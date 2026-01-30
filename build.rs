fn main() {
    // Compile Slint UI
    slint_build::compile("ui/app.slint").unwrap();

    // Register GraphQL schema for cynic
    cynic_codegen::register_schema("otp")
        .from_sdl_file("schema.graphql")
        .expect("Failed to register GraphQL schema")
        .as_default()
        .expect("Failed to set as default schema");
}
