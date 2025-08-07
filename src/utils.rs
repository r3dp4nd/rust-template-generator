use crate::template::render_template;
use std::collections::HashMap;
use std::fs::{read_to_string, write};
use std::path::Path;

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
