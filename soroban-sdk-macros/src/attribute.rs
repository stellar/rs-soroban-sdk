use quote::ToTokens;
use syn::{
    ext::IdentExt as _, punctuated::Punctuated, Attribute, Data, Error, Fields, FieldsNamed,
    FieldsUnnamed, Result,
};

/// Returns true if the attribute's path is the single ident `name`, written
/// either plainly or as a raw identifier (e.g. `#[cfg]` or `#[r#cfg]`), both of
/// which rustc treats as the same attribute.
pub fn is_attr(attr: &Attribute, name: &str) -> bool {
    attr.path().get_ident().is_some_and(|i| i.unraw() == name)
}

/// Returns true if the attribute is a doc attribute.
pub fn is_attr_doc(attr: &Attribute) -> bool {
    is_attr(attr, "doc")
}

/// Returns true if the attribute is an attribute that should be preserved and
/// passed through to code generated for the item the attribute is on.
pub fn pass_through_attr_to_gen_code(attr: &Attribute) -> bool {
    is_attr_doc(attr) || is_attr_cfg(attr) || is_attr(attr, "allow") || is_attr(attr, "deny")
}

/// Returns true if the attribute is a cfg attribute.
pub fn is_attr_cfg(attr: &Attribute) -> bool {
    is_attr(attr, "cfg")
}

/// Returns true if the attribute is a cfg_attr attribute.
pub fn is_attr_cfg_attr(attr: &Attribute) -> bool {
    is_attr(attr, "cfg_attr")
}

/// Combines an error spanned on each item with the given message into a single
/// `Result`, returning `Ok(())` if the iterator is empty.
pub fn reject_items<I>(items: I, message: &str) -> Result<()>
where
    I: IntoIterator,
    I::Item: ToTokens,
{
    let mut error: Option<Error> = None;
    for item in items {
        match &mut error {
            Some(error) => error.combine(Error::new_spanned(item, message)),
            None => error = Some(Error::new_spanned(item, message)),
        }
    }
    error.map_or(Ok(()), Err)
}

/// Modifies the input, removing any attributes on struct fields that match the attrs name list.
///
/// Currently implemented only for struct data.
pub fn remove_attributes_from_item(data: &mut Data, attrs: &[&str]) {
    let fields = match data {
        Data::Struct(data) => match &mut data.fields {
            Fields::Named(FieldsNamed { named, .. }) => named,
            Fields::Unnamed(FieldsUnnamed { unnamed, .. }) => unnamed,
            Fields::Unit => &mut Punctuated::default(), // Unit structs have no fields, nothing to do.
        },
        _ => unimplemented!("Only structs are supported by remove_attributes_from_item"),
    };
    for field in fields {
        field.attrs.retain(|attr| {
            !attr
                .path()
                .get_ident()
                .is_some_and(|ident| attrs.contains(&ident.unraw().to_string().as_str()))
        });
    }
}

#[cfg(test)]
mod test {
    use quote::{quote, ToTokens};
    use syn::DeriveInput;

    use super::{is_attr, remove_attributes_from_item};
    use syn::{parse_quote, Attribute};

    #[test]
    fn test_is_attr_matches_plain_and_raw() {
        let plain: Attribute = parse_quote!(#[cfg(any())]);
        let raw: Attribute = parse_quote!(#[r#cfg(any())]);
        assert!(is_attr(&plain, "cfg"));
        assert!(is_attr(&raw, "cfg"));
    }

    #[test]
    fn test_is_attr_rejects_other_names_and_paths() {
        let other: Attribute = parse_quote!(#[cfg_attr(any(), allow(dead_code))]);
        let path: Attribute = parse_quote!(#[a::cfg]);
        assert!(!is_attr(&other, "cfg"));
        assert!(!is_attr(&path, "cfg"));
    }

    #[test]
    fn test_remove_attributes_from_item_struct_named() {
        let input = quote! {
            struct Struct {
                f1: u32,
                #[topic]
                f2: u32,
                f3: u32,
                #[data]
                f4: u32,
            }
        };
        let expect = quote! {
            struct Struct {
                f1: u32,
                f2: u32,
                f3: u32,
                f4: u32,
            }
        };
        let mut input = syn::parse2::<DeriveInput>(input.into()).unwrap();
        remove_attributes_from_item(&mut input.data, &["topic", "data"]);
        assert_eq!(input.to_token_stream().to_string(), expect.to_string());
    }

    #[test]
    fn test_remove_attributes_from_item_struct_unnamed() {
        let input = quote! {
            struct Struct(#[topic] u32, u32, #[data] u64);
        };
        let expect = quote! {
            struct Struct(u32, u32, u64);
        };
        let mut input = syn::parse2::<DeriveInput>(input.into()).unwrap();
        remove_attributes_from_item(&mut input.data, &["topic", "data"]);
        assert_eq!(input.to_token_stream().to_string(), expect.to_string());
    }

    #[test]
    fn test_remove_attributes_from_item_struct_unit() {
        let input = quote! {
            struct Struct;
        };
        let expect = quote! {
            struct Struct;
        };
        let mut input = syn::parse2::<DeriveInput>(input.into()).unwrap();
        remove_attributes_from_item(&mut input.data, &["topic", "data"]);
        assert_eq!(input.to_token_stream().to_string(), expect.to_string());
    }
}
