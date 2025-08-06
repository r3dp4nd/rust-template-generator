use std::collections::HashMap;

pub fn render_template(template: &str, values: &HashMap<&str, String>) -> String {
    let mut result = template.to_owned();

    for (key, value) in values {
        let placeholder = format!("{{{{{}}}}}", key);
        result = result.replace(&placeholder, value);
    }

    result
}
