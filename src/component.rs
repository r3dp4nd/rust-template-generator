use std::fs::{create_dir_all, write};
use std::path::Path;

pub fn generate_component(name: &str) {
    let base_path = Path::new("src/app").join(name);
    if base_path.exists() {
        println!("The component '{}' already exists.", name);
        return;
    }

    create_dir_all(&base_path).expect("The component directory could not be created.");

    write(
        base_path.join(format!("{}.component.ts", name)),
        COMPONENT_TS.replace("{{name}}", name),
    )
    .unwrap();
    write(
        base_path.join(format!("{}.component.html", name)),
        COMPONENT_HTML,
    )
    .unwrap();
    write(
        base_path.join(format!("{}.component.css", name)),
        COMPONENT_CSS,
    )
    .unwrap();

    println!("Component '{}' generated successfully ✅", name);
}

const COMPONENT_TS: &str = r#"export class {{name | capitalize }}Component {
  constructor() {
    console.log('{{name}} component creado');
  }
}
"#;

const COMPONENT_HTML: &str = r#"<p>{{name}} funciona correctamente.</p>"#;

const COMPONENT_CSS: &str = r#"p { font-weight: bold; }"#;
