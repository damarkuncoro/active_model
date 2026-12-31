use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, Data, DeriveInput, Fields};

#[proc_macro_derive(ActiveModel, attributes(active_model))]
pub fn derive_active_model(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    let name_str = name.to_string();

    let mut validation_stmts = Vec::new();
    let mut has_id_field = false;

    if let Data::Struct(data) = &input.data {
        if let Fields::Named(fields) = &data.fields {
            for field in &fields.named {
                let field_name = field.ident.as_ref().unwrap();
                let field_name_str = field_name.to_string();

                if field_name_str == "id" {
                    has_id_field = true;
                }

                for attr in &field.attrs {
                    if attr.path().is_ident("active_model") {
                        let meta = attr.parse_nested_meta(|meta| {
                            if meta.path.is_ident("presence") {
                                validation_stmts.push(quote! {
                                    active_model::validations::presence::validate_presence(
                                        #field_name_str,
                                        &self.#field_name,
                                        errors,
                                        None
                                    );
                                });
                            } else if meta.path.is_ident("absence") {
                                validation_stmts.push(quote! {
                                    active_model::validations::presence::validate_absence(
                                        #field_name_str,
                                        &self.#field_name,
                                        errors,
                                        None
                                    );
                                });
                            } else if meta.path.is_ident("length") {
                                let mut min = quote! { None };
                                let mut max = quote! { None };
                                let mut exact = quote! { None };

                                let content;
                                syn::parenthesized!(content in meta.input);
                                while !content.is_empty() {
                                    let key_meta = content.parse::<syn::Ident>()?;
                                    content.parse::<syn::Token![=]>()?;
                                    if key_meta == "min" {
                                        let val: usize = content.parse::<syn::LitInt>()?.base10_parse()?;
                                        min = quote! { Some(#val) };
                                    } else if key_meta == "max" {
                                        let val: usize = content.parse::<syn::LitInt>()?.base10_parse()?;
                                        max = quote! { Some(#val) };
                                    } else if key_meta == "exact" {
                                        let val: usize = content.parse::<syn::LitInt>()?.base10_parse()?;
                                        exact = quote! { Some(#val) };
                                    }
                                    if content.peek(syn::Token![,]) {
                                        content.parse::<syn::Token![,]>()?;
                                    }
                                }

                                validation_stmts.push(quote! {
                                    active_model::validations::length::validate_length(
                                        #field_name_str,
                                        &self.#field_name,
                                        #min,
                                        #max,
                                        #exact,
                                        errors,
                                        None
                                    );
                                });
                            } else if meta.path.is_ident("numericality") {
                                let mut gt = quote! { None };
                                let mut gte = quote! { None };
                                let mut eq = quote! { None };
                                let mut lt = quote! { None };
                                let mut lte = quote! { None };

                                let content;
                                syn::parenthesized!(content in meta.input);
                                while !content.is_empty() {
                                    let key_meta = content.parse::<syn::Ident>()?;
                                    content.parse::<syn::Token![=]>()?;
                                    let val: f64 = content.parse::<syn::LitFloat>()
                                        .map(|l| l.base10_parse::<f64>())
                                        .unwrap_or_else(|_| content.parse::<syn::LitInt>().unwrap().base10_parse::<f64>())?;

                                    if key_meta == "greater_than" {
                                        gt = quote! { Some(#val) };
                                    } else if key_meta == "greater_than_or_equal_to" {
                                        gte = quote! { Some(#val) };
                                    } else if key_meta == "equal_to" {
                                        eq = quote! { Some(#val) };
                                    } else if key_meta == "less_than" {
                                        lt = quote! { Some(#val) };
                                    } else if key_meta == "less_than_or_equal_to" {
                                        lte = quote! { Some(#val) };
                                    }

                                    if content.peek(syn::Token![,]) {
                                        content.parse::<syn::Token![,]>()?;
                                    }
                                }

                                validation_stmts.push(quote! {
                                    active_model::validations::numericality::validate_numericality(
                                        #field_name_str,
                                        self.#field_name as f64,
                                        #gt,
                                        #gte,
                                        #eq,
                                        #lt,
                                        #lte,
                                        errors,
                                        None
                                    );
                                });
                            } else if meta.path.is_ident("format") {
                                let value = meta.value()?;
                                let pattern_lit: syn::LitStr = value.parse()?;
                                let pattern = pattern_lit.value();

                                validation_stmts.push(quote! {
                                    active_model::validations::format::validate_format(
                                        #field_name_str,
                                        self.#field_name.as_ref(),
                                        #pattern,
                                        errors,
                                        None
                                    );
                                });
                            }
                            Ok(())
                        });
                        let _ = meta;
                    }
                }
            }
        }
    }

    let to_key_impl = if has_id_field {
        quote! {
            fn to_key(&self) -> Option<Vec<String>> {
                Some(vec![self.id.to_string()])
            }
        }
    } else {
        quote! {
            fn to_key(&self) -> Option<Vec<String>> {
                None
            }
        }
    };

    let expanded = quote! {
        impl active_model::ActiveModelName for #name {
            fn model_name() -> active_model::ModelName {
                active_model::ModelName::new(#name_str)
            }
        }

        impl active_model::Validate for #name {
            fn validate(&self, errors: &mut active_model::Errors) {
                #(#validation_stmts)*
            }
        }

        impl active_model::Dirty for #name {
            fn is_changed(&self) -> bool {
                false
            }
            fn changed_attributes(&self) -> Vec<String> {
                Vec::new()
            }
            fn was_changed(&self, _attribute: &str) -> bool {
                false
            }
            fn changes_applied(&mut self) {}
            fn clear_changes_information(&mut self) {}
            fn restore_attributes(&mut self) {}
        }

        impl active_model::Conversion for #name {
            #to_key_impl
        }

        impl active_model::ActiveModel for #name {}
    };

    TokenStream::from(expanded)
}
