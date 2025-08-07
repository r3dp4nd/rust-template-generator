use std::collections::HashMap;
use std::fs::create_dir_all;
use std::path::Path;

use crate::utils::render_to_file;

pub fn generate_component(name: &str) {
    let base_path = Path::new("src/app").join(name);
    if base_path.exists() {
        println!("The component '{}' already exists.", name);
        return;
    }

    create_dir_all(&base_path).expect("The component directory could not be created.");

    let mut context = HashMap::new();
    context.insert("name", name.to_string());
    context.insert("service", "true".to_string());

    render_to_file(
        "templates/component.ts.txt",
        base_path.join(format!("{}.component.ts", name)),
        &context,
    );
    render_to_file(
        "templates/component.html.txt",
        base_path.join(format!("{}.component.html", name)),
        &context,
    );
    render_to_file(
        "templates/component.css.txt",
        base_path.join(format!("{}.component.css", name)),
        &context,
    );

    println!("Component '{}' generated successfully ✅", name);
}
