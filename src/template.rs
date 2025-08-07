#![allow(unused_variables)]
use std::collections::HashMap;

/// Replaces `{{var}}` variables and evaluates `{{if var}} ... {{endif}}` conditionals.
pub fn render_template(template: &str, values: &HashMap<&str, String>) -> String {
    let mut result = String::new();
    let mut lines = template.lines();

    let mut skip_block = false;
    let mut inside_if = false;

    while let Some(line) = lines.next() {
        if let Some(var_name) = line
            .trim()
            .strip_prefix("{{if")
            .and_then(|s| s.strip_suffix("}}"))
        {
            inside_if = true;
            let condition = values.get(var_name).map(|v| v == "true").unwrap_or(false);
            skip_block = !condition;
            continue;
        }

        if line.trim() == "{{endif}}" {
            inside_if = false;
            skip_block = false;
            continue;
        }

        if skip_block {
            continue;
        }

        // Replace {{var}} on the current line
        let mut replaced_line = line.to_string();
        for (key, val) in values {
            let placeholder = format!("{{{{{}}}}}", key);
            replaced_line = replaced_line.replace(&placeholder, val);
        }

        result.push_str(&replaced_line);
        result.push('\n');
    }

    result
}
