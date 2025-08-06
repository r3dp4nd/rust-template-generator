use std::fs::{create_dir_all, write};
use std::path::Path;

pub fn generate_project_structure(project_name: &str) {
    let root = Path::new(project_name);

    // Create the project root folder
    if root.exists() {
        println!("The folder '{}' already exists.", project_name);
        return;
    }

    // Create folder
    let src_app = root.join("src/app");
    create_dir_all(&src_app).expect("Could not create folder structure.");

    // Create files
    write(root.join("index.html"), INDEX_HTML).unwrap();
    write(root.join("main.ts"), MAIN_TS).unwrap();
    write(root.join("tsconfig.json"), TSCONFIG).unwrap();

    write(src_app.join("app.component.ts"), APP_COMPONENT_TS).unwrap();
    write(src_app.join("app.component.html"), APP_COMPONENT_HTML).unwrap();
    write(src_app.join("app.component.css"), APP_COMPONENT_CSS).unwrap();
    write(src_app.join("app.module.ts"), APP_MODULE_TS).unwrap();

    println!("Project '{}' created successfully ✅", project_name);
}

const INDEX_HTML: &str = r#"<!DOCTYPE html>
<html>
  <head>
    <title>My App</title>
  </head>
  <body>
    <app-root></app-root>
  </body>
</html>
"#;

const MAIN_TS: &str = r#"import { AppModule } from './app/app.module';

function bootstrap() {
  console.log('Aplicación iniciada');
}

bootstrap();
"#;

const TSCONFIG: &str = r#"{
  "compilerOptions": {
    "target": "es2015",
    "module": "es2020",
    "moduleResolution": "node",
    "outDir": "./dist",
    "rootDir": "./src"
  }
}
"#;

const APP_COMPONENT_TS: &str = r#"export class AppComponent {
  title = 'my-app';
}
"#;

const APP_COMPONENT_HTML: &str = r#"<h1>¡Hola desde Angular CLI en Rust!</h1>"#;

const APP_COMPONENT_CSS: &str = r#"h1 { color: blue; }"#;

const APP_MODULE_TS: &str = r#"import { AppComponent } from './app.component';

export class AppModule {
  bootstrap() {
    console.log('AppModule bootstrapped');
  }
}
"#;
