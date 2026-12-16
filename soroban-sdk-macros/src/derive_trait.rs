use crate::default_crate_path;
use darling::{ast::NestedMeta, Error, FromMeta};
use proc_macro2::TokenStream as TokenStream2;
use quote::{format_ident, quote};
use syn::{ext::IdentExt as _, parse2, spanned::Spanned, ItemTrait, Path, TraitItem};

// See soroban-sdk/docs/contracttrait.md for documentation on how this works.

fn default_spec_export() -> bool {
    // The contracttrait macro defaults to not exporting the spec because most uses of the macro on
    // a trait are providing machinery for contracts to call `impl Trait for Contract` and that
    // impl will publish specs appropriately. This default may be surprising at first because in
    // most other places the default for spec export is true, but for traits it is false.
    false
}

#[derive(Debug, FromMeta)]
struct Args {
    #[darling(default = "default_crate_path")]
    crate_path: Path,
    spec_name: Option<String>,
    #[darling(default = "default_spec_export")]
    spec_export: bool,
    args_name: Option<String>,
    client_name: Option<String>,
}

pub fn derive_trait(metadata: TokenStream2, input: TokenStream2) -> TokenStream2 {
    match derive_or_err(metadata, input) {
        Ok(tokens) => tokens,
        Err(err) => err.write_errors(),
    }
}

fn derive_or_err(metadata: TokenStream2, input: TokenStream2) -> Result<TokenStream2, Error> {
    let args = NestedMeta::parse_meta_list(metadata.into())?;
    let args = Args::from_list(&args)?;
    let input: ItemTrait = parse2(input)?;

    let path = &args.crate_path;
    let spec_name = args
        .spec_name
        .unwrap_or_else(|| format!("{}Spec", input.ident.unraw()));
    let spec_ident = format_ident!("{spec_name}");
    let spec_export = args.spec_export;
    let args_name = args
        .args_name
        .unwrap_or_else(|| format!("{}Args", input.ident.unraw()));
    let client_name = args
        .client_name
        .unwrap_or_else(|| format!("{}Client", input.ident.unraw()));

    // Macro invocations in the trait are not expanded here, so whatever they
    // generate is not seen. Error on each invocation.
    let macro_item_errors = input.items.iter().filter_map(|i| match i {
        TraitItem::Macro(m) => Some(
            syn::Error::new(
                m.mac.path.span(),
                "macro invocations are not supported in `#[contracttrait]` traits because items they \
                 generate are not seen by `#[contracttrait]`, so generated functions are not \
                 exported by contracts implementing the trait; write the items directly in the \
                 trait",
            )
            .into_compile_error(),
        ),
        _ => None,
    });

    Ok(quote! {
        #(#macro_item_errors)*
        pub struct #spec_ident;
        #[#path::contractspecfn(crate_path = #path, name = #spec_name, export = #spec_export)]
        #[#path::contractargs(name = #args_name)]
        #[#path::contractclient(crate_path = #path, name = #client_name)]
        #[#path::contractimpl_trait_macro(crate_path = #path)]
        #input
    }
    .into())
}
