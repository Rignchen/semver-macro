use proc_macro::TokenStream;
use proc_macro2::{Ident, Span, TokenStream as TokenStream2};
use proc_macro_error::abort;
use quote::quote_spanned;
use semver::{Comparator, VersionReq};

pub fn parse_and_emit(input: &str, span: Span) -> TokenStream {
    let version_req: VersionReq = input.parse().unwrap_or_else(|e| abort!(span, "{}", e));
    emit(&version_req, span).into()
}

fn emit(version_req: &VersionReq, span: Span) -> TokenStream2 {
    let quoted = version_req
        .comparators
        .iter()
        .map(|c| quote_comparator(c, span));

    quote_spanned! {
        span =>
        ::semver::VersionReq {
            comparators: ::std::vec![#(#quoted),*],
        }
    }
}

fn quote_comparator(comparator: &Comparator, span: Span) -> TokenStream2 {
    let op = Ident::new(&format!("{:?}", comparator.op), span);
    let major = comparator.major;
    let minor = quote_option(comparator.minor, span);
    let patch = quote_option(comparator.patch, span);

    quote_spanned! {
        span =>
        ::semver::Comparator {
            op: ::semver::Op::#op,
            major: #major,
            minor: #minor,
            patch: #patch,
            pre: ::semver::Prerelease::EMPTY,
        }
    }
}

fn quote_option<T: quote::ToTokens>(option: Option<T>, span: Span) -> TokenStream2 {
    match option {
        Some(value) => quote_spanned!(span => ::core::option::Option::Some(#value)),
        None => quote_spanned!(span => ::core::option::Option::None),
    }
}
