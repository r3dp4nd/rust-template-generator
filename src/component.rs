use std::collections::HashMap;
use std::fs::{create_dir_all, read_to_string, write};
use std::path::Path;

use crate::template::render_template;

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

pub fn render_to_file(
    template_path: &str,
    dest_path: impl AsRef<Path>,
    context: &HashMap<&str, String>,
) {
    println!(
        "Rendering template '{}' to '{}'.",
        template_path,
        dest_path.as_ref().display()
    );
    let raw = read_to_string(template_path).expect("Could not read template file.");
    let content = render_template(&raw, context);
    write(dest_path, content).expect("The output file could not be written.")
}
