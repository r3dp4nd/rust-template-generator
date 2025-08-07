use crate::utils::render_to_file;
use std::collections::HashMap;
use std::fs::create_dir_all;
use std::path::Path;

pub fn generate_service(name: &str) {
    let base_path = Path::new("src/service").join(name);
    if base_path.exists() {
        println!("The service '{}' already exists.", name);
        return;
    }

    create_dir_all(&base_path).expect("The service directory could not be created");

    let mut context = HashMap::new();
    context.insert("name", name.to_string());

    render_to_file(
        "templates/service.ts.txt",
        &base_path.join(format!("{}.service.ts", name)),
        &context,
    );

    println!("Service '{}' generated successfully 🛠️", name);
}
