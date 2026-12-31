use super::escape_xml::escape_xml;
use super::sanitize_tag_name::sanitize_tag_name;
use serde_json::Value;
use std::fmt::Write;

pub(super) fn write_element(output: &mut String, name: &str, value: &Value) {
    let tag = sanitize_tag_name(name);
    match value {
        Value::Null => {
            let _ = write!(output, "<{tag} nil=\"true\"/>");
        }
        Value::Bool(boolean) => {
            let _ = write!(output, "<{tag} type=\"boolean\">{boolean}</{tag}>");
        }
        Value::Number(number) => {
            let kind = if number.is_i64() || number.is_u64() {
                "integer"
            } else {
                "float"
            };
            let _ = write!(output, "<{tag} type=\"{kind}\">{number}</{tag}>");
        }
        Value::String(string) => {
            let _ = write!(output, "<{tag}>{}</{tag}>", escape_xml(string));
        }
        Value::Array(items) => {
            let _ = write!(output, "<{tag} type=\"array\">");
            for item in items {
                write_element(output, "item", item);
            }
            let _ = write!(output, "</{tag}>");
        }
        Value::Object(fields) => {
            let _ = write!(output, "<{tag} type=\"hash\">");
            for (name, field) in fields {
                write_element(output, name, field);
            }
            let _ = write!(output, "</{tag}>");
        }
    }
}
