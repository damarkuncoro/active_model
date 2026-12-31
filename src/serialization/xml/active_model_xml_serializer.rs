use serde::Serialize;

/// Selection and root-name options for XML serialization.
#[derive(Debug, Clone, Copy, Default)]
pub struct XmlSerializationOptions<'a> {
    pub root: Option<&'a str>,
    pub only: Option<&'a [&'a str]>,
    pub except: &'a [&'a str],
    pub skip_types: bool,
    pub dasherize: bool,
}

/// Recursive XML options for nested values and association arrays.
#[derive(Debug, Clone, Copy, Default)]
pub struct NestedXmlSerializationOptions<'a> {
    pub root: Option<&'a str>,
    pub only: Option<&'a [&'a str]>,
    pub except: &'a [&'a str],
    pub skip_types: bool,
    pub dasherize: bool,
    pub include: &'a [(&'a str, NestedXmlSerializationOptions<'a>)],
    pub methods: &'a [(&'a str, serde_json::Value)],
}

pub trait ActiveModelXmlSerializer: Serialize {
    fn to_xml(&self) -> Result<String, serde_json::Error> {
        self.to_xml_with(XmlSerializationOptions::default())
    }

    fn to_xml_with(
        &self,
        options: XmlSerializationOptions<'_>,
    ) -> Result<String, serde_json::Error> {
        let mut value = serde_json::to_value(self)?;
        filter_fields(&mut value, options);
        let root = sanitize_tag_name(options.root.unwrap_or("object"), options.dasherize);
        let mut output = String::new();
        write_element(
            &mut output,
            &root,
            &value,
            options.skip_types,
            options.dasherize,
        );
        Ok(output)
    }

    fn to_xml_with_nested_options(
        &self,
        options: NestedXmlSerializationOptions<'_>,
    ) -> Result<String, serde_json::Error> {
        let mut value = serde_json::to_value(self)?;
        apply_nested_options(&mut value, options);
        let root = sanitize_tag_name(options.root.unwrap_or("object"), options.dasherize);
        let mut output = String::new();
        write_element(
            &mut output,
            &root,
            &value,
            options.skip_types,
            options.dasherize,
        );
        Ok(output)
    }
}

impl<T: Serialize> ActiveModelXmlSerializer for T {}

mod apply_nested_options;
mod escape_xml;
mod filter_fields;
mod sanitize_tag_name;
mod write_element;

use apply_nested_options::apply_nested_options;
use filter_fields::filter_fields;
use sanitize_tag_name::sanitize_tag_name;
use write_element::write_element;
