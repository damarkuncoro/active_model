use super::escape_xml::escape_xml;
use super::sanitize_tag_name::sanitize_tag_name;
use serde_json::Value;
use std::fmt::Write;

pub(super) fn write_element(
    output: &mut String,
    name: &str,
    value: &Value,
    skip_types: bool,
    dasherize: bool,
) {
    let tag = sanitize_tag_name(name, dasherize);
    match value {
        Value::Null => {
            let _ = write!(output, "<{tag} nil=\"true\"/>");
        }
        Value::Bool(boolean) => {
            if skip_types {
                let _ = write!(output, "<{tag}>{boolean}</{tag}>");
            } else {
                let _ = write!(output, "<{tag} type=\"boolean\">{boolean}</{tag}>");
            }
        }
        Value::Number(number) => {
            let kind = if number.is_i64() || number.is_u64() {
                "integer"
            } else {
                "float"
            };
            if skip_types {
                let _ = write!(output, "<{tag}>{number}</{tag}>");
            } else {
                let _ = write!(output, "<{tag} type=\"{kind}\">{number}</{tag}>");
            }
        }
        Value::String(string) => {
            let _ = write!(output, "<{tag}>{}</{tag}>", escape_xml(string));
        }
        Value::Array(items) => {
            if skip_types {
                let _ = write!(output, "<{tag}>");
            } else {
                let _ = write!(output, "<{tag} type=\"array\">");
            }
            for item in items {
                write_element(output, "item", item, skip_types, dasherize);
            }
            let _ = write!(output, "</{tag}>");
        }
        Value::Object(fields) => {
            if skip_types {
                let _ = write!(output, "<{tag}>");
            } else {
                let _ = write!(output, "<{tag} type=\"hash\">");
            }
            for (name, field) in fields {
                write_element(output, name, field, skip_types, dasherize);
            }
            let _ = write!(output, "</{tag}>");
        }
    }
}
