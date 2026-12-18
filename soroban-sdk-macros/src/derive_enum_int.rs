use itertools::MultiUnzip;
use proc_macro2::TokenStream as TokenStream2;
use quote::{format_ident, quote};
use stellar_xdr::{ScSpecUdtEnumV0, StringM};
use syn::{
    ext::IdentExt as _, spanned::Spanned, Attribute, DataEnum, Error, ExprLit, Ident, Lit, Path,
    Visibility,
};

use stellar_xdr::ScSpecUdtEnumCaseV0;

use crate::{
    doc::docs_from_attrs,
    spec::{const_view_string, spec_type_def_gen},
};

// TODO: Add conversions to/from ScVal types.

pub fn derive_type_enum_int(
    path: &Path,
    vis: &Visibility,
    enum_ident: &Ident,
    attrs: &[Attribute],
    data: &DataEnum,
) -> TokenStream2 {
    // Collect errors as they are encountered and emit them at the end.
    let mut errors = Vec::<Error>::new();

    let variants = &data.variants;
    let (spec_cases, try_froms, try_intos): (Vec<_>, Vec<_>, Vec<_>) = variants
        .iter()
        .map(|v| {
            let ident = &v.ident;
            let name = &ident.unraw().to_string();
            let discriminant: u32 = if let syn::Expr::Lit(ExprLit {
                lit: Lit::Int(ref lit_int),
                ..
            }) = v.discriminant.as_ref().unwrap().1
            {
                lit_int.base10_parse().unwrap_or_else(|_| {
                    errors.push(Error::new(
                        lit_int.span(),
                        "unsupported discriminant value on enum variant, must be parseable as u32",
                    ));
                    0
                })
            } else {
                errors.push(Error::new(
                    v.discriminant.as_ref().unwrap().1.span(),
                    "unsupported discriminant value on enum variant",
                ));
                0
            };
            let spec_case = ScSpecUdtEnumCaseV0 {
                doc: docs_from_attrs(&v.attrs),
                name: name.try_into().unwrap_or_else(|_| {
                    errors.push(Error::new(
                        ident.span(),
                        format!("enum variant name is too long: {}, max is 60", name.len()),
                    ));
                    StringM::default()
                }),
                value: discriminant,
            };
            let try_from = quote! { #discriminant => Self::#ident };
            let try_into = quote! { #enum_ident::#ident => #discriminant.into() };
            (spec_case, try_from, try_into)
        })
        .multiunzip();

    // If errors have occurred, render them instead.
    if !errors.is_empty() {
        let compile_errors = errors.iter().map(Error::to_compile_error);
        return quote! { #(#compile_errors)* };
    }

    // Build the spec entry once.
    let spec = ScSpecUdtEnumV0 {
        doc: docs_from_attrs(attrs),
        // set to empty string always because the field is no longer used
        lib: StringM::default(),
        name: enum_ident.unraw().to_string().try_into().unwrap(),
        cases: spec_cases.try_into().unwrap(),
    };

    // Generated code spec. The spec entry is rendered as the equivalent
    // const::ScSpecEntry, which the contract crate encodes to XDR at compile time.
    let spec_type_def = spec_type_def_gen(path, enum_ident, None, None, None);
    let spec_gen = {
        let doc = const_view_string(path, &spec.doc);
        let lib = const_view_string(path, &spec.lib);
        let cases = spec.cases.iter().map(|c| {
            let doc = const_view_string(path, &c.doc);
            let name = const_view_string(path, &c.name);
            let value = c.value;
            quote!(#path::xdr::r#const::ScSpecUdtEnumCaseV0 { doc: #doc, name: #name, value: #value })
        });
        let spec_entry = quote! {
            #path::xdr::r#const::ScSpecEntry::UdtEnumV0(#path::xdr::r#const::ScSpecUdtEnumV0 {
                doc: #doc,
                lib: #lib,
                name: #path::xdr::r#const::StringM::try_from_str_or_panic(<#enum_ident as #path::SpecName>::SPEC_NAME),
                cases: #path::xdr::r#const::VecM::try_from_slice_or_panic(&[#(#cases),*]),
            })
        };
        let spec_xdr_doc = crate::spec::spec_xdr_doc();
        let spec_ident = format_ident!(
            "__SPEC_XDR_TYPE_{}",
            enum_ident.unraw().to_string().to_uppercase()
        );
        quote! {
            #[doc(hidden)]
            #[allow(dead_code)]
            #[cfg_attr(target_family = "wasm", link_section = "contractspecv0")]
            static #spec_ident: [u8; #enum_ident::spec_xdr().len()] = #enum_ident::spec_xdr();

            impl #enum_ident {
                const __SPEC_XDR_ENTRY: #path::xdr::r#const::ScSpecEntry = #spec_entry;

                #spec_xdr_doc

                pub const fn spec_xdr() -> [u8; #enum_ident::__SPEC_XDR_ENTRY.const_xdr_len()] {
                    const { #enum_ident::__SPEC_XDR_ENTRY.const_to_xdr() }
                }
            }
        }
    };

    // Output.
    let mut output = quote! {
        #spec_type_def

        #spec_gen

        #[automatically_derived]
        impl #path::TryFromVal<#path::Env, #path::Val> for #enum_ident {
            type Error = #path::ConversionError;
            #[inline(always)]
            fn try_from_val(env: &#path::Env, val: &#path::Val) -> Result<Self, #path::ConversionError> {
                use #path::TryIntoVal;
                let discriminant: u32 = val.try_into_val(env)?;
                Ok(match discriminant {
                    #(#try_froms,)*
                    _ => Err(#path::ConversionError{})?,
                })
            }
        }

        #[automatically_derived]
        impl #path::TryFromVal<#path::Env, #enum_ident> for #path::Val {
            type Error = #path::ConversionError;
            #[inline(always)]
            fn try_from_val(env: &#path::Env, val: &#enum_ident) -> Result<Self, #path::ConversionError> {
                Ok(match val {
                    #(#try_intos,)*
                })
            }
        }

        #[automatically_derived]
        impl #path::TryFromVal<#path::Env, &#enum_ident> for #path::Val {
            type Error = #path::ConversionError;
            #[inline(always)]
            fn try_from_val(env: &#path::Env, val: &&#enum_ident) -> Result<Self, #path::ConversionError> {
                <_ as #path::TryFromVal<#path::Env, #enum_ident>>::try_from_val(env, *val)
            }
        }
    };

    // Additional output when testutils are enabled.
    if cfg!(feature = "testutils") {
        let arbitrary_tokens =
            crate::arbitrary::derive_arbitrary_enum_int(path, vis, enum_ident, data);
        output.extend(quote! {
            #[automatically_derived]
            impl #path::TryFromVal<#path::Env, #path::xdr::ScVal> for #enum_ident {
                type Error = #path::xdr::Error;
                #[inline(always)]
                fn try_from_val(env: &#path::Env, val: &#path::xdr::ScVal) -> Result<Self, #path::xdr::Error> {
                    if let #path::xdr::ScVal::U32(discriminant) = val {
                        Ok(match *discriminant {
                            #(#try_froms,)*
                            _ => Err(#path::xdr::Error::Invalid)?,
                        })
                    } else {
                        Err(#path::xdr::Error::Invalid)
                    }
                }
            }

            #[automatically_derived]
            impl TryInto<#path::xdr::ScVal> for &#enum_ident {
                type Error = #path::xdr::Error;
                #[inline(always)]
                fn try_into(self) -> Result<#path::xdr::ScVal, #path::xdr::Error> {
                    Ok(match self {
                        #(#try_intos,)*
                    })
                }
            }

            #[automatically_derived]
            impl TryInto<#path::xdr::ScVal> for #enum_ident {
                type Error = #path::xdr::Error;
                #[inline(always)]
                fn try_into(self) -> Result<#path::xdr::ScVal, #path::xdr::Error> {
                    Ok(match self {
                        #(#try_intos,)*
                    })
                }
            }

            #arbitrary_tokens
        });
    }
    output
}
