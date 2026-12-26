use crate::{
    FrozenOptions,
    coder::generator::{bits::Bits, helpers::*},
    common::format_args,
    errors::TbError,
    spec::{CategorySpec, ErrorSpec, IO_OTHER, ModuleSpec, ReprType, Spec, WrappedSpec},
};
use proc_macro2::{Ident, Literal, TokenStream};
use quote::{format_ident, quote};
use std::{num::TryFromIntError, str::FromStr};

pub struct ModuleGenerator<'a> {
    opts: &'a FrozenOptions,
    spec: &'a Spec,
    module: &'a ModuleSpec,
    /// add a module doc string to the generated code
    mod_doc: bool,
    /// bit calculations' results
    bits: Bits,
}

impl<'a> ModuleGenerator<'a> {
    pub fn new(
        opts: &'a FrozenOptions,
        spec: &'a Spec,
        module: &'a ModuleSpec,
        mod_doc: bool,
    ) -> Result<ModuleGenerator<'a>, TbError> {
        Ok(Self {
            opts,
            spec,
            module,
            mod_doc,
            bits: Bits::calculate(spec, module)?,
        })
    }

    pub fn rust(&self) -> Result<TokenStream, TbError> {
        let module_doc = self.module_doc_tokens();
        let private_modules = self.private_modules_tokens();
        let category_tokens = self.category_tokens();
        let error_kind_tokens = self.error_kind_tokens();
        let error_tokens = self.error_tokens();
        let category_types = self.category_types_tokens();
        let category_constants = self.category_constants_tokens();
        let error_kind_constants = self.error_kind_constants_tokens();
        let test = self.test_tokens();
        Ok(quote! {
            #module_doc
            #category_tokens
            #error_kind_tokens
            #error_tokens
            #category_types
            #private_modules
            #category_constants
            #error_kind_constants
            #test
        })
    }

    fn private_modules_tokens(&self) -> TokenStream {
        let constants_tokens = self.private_constants_tokens();
        let types = self.private_types();
        let category_names = self.private_category_names();
        let error_names = self.private_error_names();
        let error_display = self.private_error_display();

        let category_names_mod = category_names_mod_ident();
        let error_names_mod = error_names_mod_ident();
        let error_displays_mod = error_displays_mod_ident();
        let private_mod = private_mod_ident();

        quote! {
            mod #category_names_mod {
                #category_names
            }
            mod #error_names_mod {
                #error_names
            }
            mod #error_displays_mod {
                #error_display
            }
            mod #private_mod {
                #constants_tokens
                #types
            }
        }
    }

    fn private_constants_tokens(&self) -> TokenStream {
        let wrapping = self.module.has_wrapped_categories();
        let repr_type = if wrapping && self.module.repr.is_none() {
            quote! { <::tighterror::Bits<KIND_BITS> as ::tighterror::Repr>::R }
        } else {
            let ident = self.bits.repr_type.ident();
            quote! { #ident }
        };
        let n_category_bits = Literal::usize_unsuffixed(self.bits.category);
        let n_variant_bits_lower_bound = Literal::usize_unsuffixed(self.bits.variant_lower_bound);
        let var_bits = if wrapping {
            let err_kind_name = self.err_kind_name_ident();
            quote! { var_bits(#n_variant_bits_lower_bound, &super::#err_kind_name::WRAPPED_BITS) }
        } else {
            quote! { #n_variant_bits_lower_bound }
        };
        let n_categories = self.n_category_slots_literal();
        let category_max = self
            .usize_to_repr_type_literal(self.module.category_max())
            .unwrap();
        let variant_max = |c: Option<&CategorySpec>| {
            let max = c.map_or(0, |c| c.error_number_max());
            self.usize_to_repr_type_literal(max).unwrap()
        };
        let variant_maxes_iter = self.module.category_slots().into_iter().map(variant_max);

        let optional_tokens = if self.bits.category == 0 {
            quote! {}
        } else {
            quote! {
                pub const CAT_MASK: R = (R::MAX >> (R::BITS as usize - CAT_BITS)) << VAR_BITS;
            }
        };

        let kind_bits_check = match self.module.repr {
            Some(r) => {
                let msg = format!(
                    "module `{}`: `repr {}` holds fewer bits than the error kinds need",
                    self.module.name(),
                    r.name()
                );
                quote! { const _: () = ::core::assert!(KIND_BITS <= R::BITS as usize, #msg); }
            }
            None => quote! { const _: () = ::core::assert!(KIND_BITS <= R::BITS as usize); },
        };

        let variant_bits_check = match self.module.variant_bits {
            Some(set) if wrapping => {
                let msg = format!(
                    "module `{}`: `variant-bits {set}` holds fewer bits than the wrapped error kinds need",
                    self.module.name()
                );
                let set = Literal::usize_unsuffixed(set);
                quote! { const _: () = ::core::assert!(VAR_BITS == #set, #msg); }
            }
            _ => TokenStream::default(),
        };

        let var_bits_fn = if wrapping {
            quote! {
                const fn var_bits(own: usize, wrapped: &[usize]) -> usize {
                    let mut bits = own;
                    let mut i = 0;
                    while i < wrapped.len() {
                        if wrapped[i] > bits {
                            bits = wrapped[i];
                        }
                        i += 1;
                    }
                    bits
                }
            }
        } else {
            TokenStream::default()
        };

        quote! {
            pub const CAT_BITS: usize = #n_category_bits;
            pub const VAR_BITS: usize = #var_bits;
            pub const KIND_BITS: usize = CAT_BITS + VAR_BITS;
            pub type R = #repr_type;
            pub const CAT_MAX: R = #category_max;
            pub const VAR_MASK: R = R::MAX >> (R::BITS as usize - VAR_BITS);
            pub static VAR_MAXES: [R; #n_categories] = [
                #(#variant_maxes_iter),*
            ];
            #optional_tokens
            #kind_bits_check
            #variant_bits_check
            const _: () = ::core::assert!(CAT_BITS <= usize::BITS as usize); // for casting to usize
            #var_bits_fn
        }
    }

    fn private_types(&self) -> TokenStream {
        quote! {
            pub(super) struct Ident<'a>(pub(super) &'a str);
            impl ::core::fmt::Debug for Ident<'_> {
                #[inline]
                fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                    f.pad(self.0)
                }
            }
        }
    }

    fn private_category_names(&self) -> TokenStream {
        let n_categories = self.n_category_slots_literal();
        let category_consts_iter = self.module.category_slots().into_iter().map(|c| match c {
            Some(c) => {
                let ident = format_ident!("{}", c.ident_name());
                quote! { #ident }
            }
            None => quote! { "" },
        });
        let mut tokens = TokenStream::default();
        for c in &self.module.categories {
            let ident_name = c.ident_name();
            let const_name = format_ident!("{}", ident_name);
            tokens = quote! {
                #tokens
                pub const #const_name: &str = #ident_name;
            }
        }
        quote! {
            #tokens
            pub static A_: [&str; #n_categories] = [
                #(#category_consts_iter),*
            ];
        }
    }

    fn private_error_names(&self) -> TokenStream {
        let cat_iter = self
            .own_categories()
            .map(|c| self.private_category_error_names(c));
        let cat_arr_iter = self.error_table_refs();
        let n_categories = self.n_category_slots_literal();
        quote! {
            #(#cat_iter)*
            pub static A_: [&[&str]; #n_categories] = [
                #(#cat_arr_iter),*
            ];
        }
    }

    fn private_category_error_names(&self, c: &CategorySpec) -> TokenStream {
        let cat_mod_ident = format_ident!("{}", c.module_name());
        let const_iter = c.errors.iter().map(|e| {
            let name = e.name.as_str();
            let const_ident = format_ident!("{}", name);
            quote! {
                pub(crate) const #const_ident: &str = #name
            }
        });
        let arr_iter = self.error_table_entries(c);
        let n_entries = Literal::usize_unsuffixed(c.error_number_max() + 1);
        quote! {
            pub(crate) mod #cat_mod_ident {
                #(#const_iter);* ;

                pub static A_: [&str; #n_entries] = [
                    #(#arr_iter),*
                ];
            }
        }
    }

    fn error_table_refs(&self) -> Vec<TokenStream> {
        self.module
            .category_slots()
            .into_iter()
            .map(|c| match c {
                Some(c) if c.wrapped.is_none() => {
                    let cat_mod_ident = format_ident!("{}", c.module_name());
                    quote! { &#cat_mod_ident::A_ }
                }
                _ => quote! { &[] },
            })
            .collect()
    }

    fn error_table_entries(&self, c: &CategorySpec) -> Vec<TokenStream> {
        let mut entries = vec![quote! { "" }; c.error_number_max() + 1];
        for (n, e) in c.numbered_errors() {
            let const_ident = format_ident!("{}", e.name);
            entries[n] = quote! { #const_ident };
        }
        entries
    }

    fn private_error_display(&self) -> TokenStream {
        let cat_iter = self
            .own_categories()
            .map(|c| self.private_category_error_display(c));
        let cat_arr_iter = self.error_table_refs();
        let n_categories = self.n_category_slots_literal();
        quote! {
            #(#cat_iter)*
            pub static A_: [&[&str]; #n_categories] = [
                #(#cat_arr_iter),*
            ];
        }
    }

    fn private_category_error_display(&self, c: &CategorySpec) -> TokenStream {
        let cat_mod_ident = format_ident!("{}", c.module_name());
        let error_names_mod = error_names_mod_ident();
        let add_names_mod_import = c.errors.iter().any(|e| e.display.is_none());
        let const_iter = c.errors.iter().map(|e| {
            let const_ident = format_ident!("{}", e.name);
            if let Some(ref display) = e.display {
                quote! {
                    pub(crate) const #const_ident: &str = #display
                }
            } else {
                quote! {
                    const #const_ident: &str = #error_names_mod::#cat_mod_ident::#const_ident
                }
            }
        });
        let arr_iter = self.error_table_entries(c);
        let n_entries = Literal::usize_unsuffixed(c.error_number_max() + 1);

        let names_mod_import = if add_names_mod_import {
            quote! { use super::super::#error_names_mod; }
        } else {
            TokenStream::default()
        };

        quote! {
            pub(crate) mod #cat_mod_ident {
                #names_mod_import

                #(#const_iter);* ;

                pub static A_: [&str; #n_entries] = [
                    #(#arr_iter),*
                ];
            }
        }
    }

    fn category_tokens(&self) -> TokenStream {
        let err_cat_name = self.err_cat_name_ident();
        let err_cat_name_str = self.module.err_cat_name();
        let err_cat_doc = doc_tokens(self.module.err_cat_doc());
        let category_names_mod = category_names_mod_ident();
        let private_mod = private_mod_ident();
        quote! {
            #err_cat_doc
            #[derive(
                ::core::marker::Copy,
                ::core::clone::Clone,
                ::core::cmp::Eq,
                ::core::cmp::PartialEq,
                ::core::cmp::Ord,
                ::core::cmp::PartialOrd,
                ::core::hash::Hash
            )]
            #[repr(transparent)]
            pub struct #err_cat_name(#private_mod::R);

            impl #err_cat_name {
                #[inline]
                const fn new(v: #private_mod::R) -> Self {
                    Self(v)
                }

                #[doc = " Returns the name of the error category."]
                #[inline]
                pub fn name(&self) -> &'static str {
                    #category_names_mod::A_[self.0 as usize]
                }
            }

            impl tighterror::Category for #err_cat_name {
                type R = #private_mod::R;
                const BITS: usize = #private_mod::CAT_BITS;

                #[inline]
                fn name(&self) -> &'static str {
                    self.name()
                }
            }

            impl ::core::fmt::Display for #err_cat_name {
                #[inline]
                fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                    f.pad(self.name())
                }
            }

            impl ::core::fmt::Debug for #err_cat_name {
                #[inline]
                fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                    f.debug_tuple(#err_cat_name_str)
                        .field(&#private_mod::Ident(self.name()))
                        .finish()
                }
            }
        }
    }

    fn error_kind_tokens(&self) -> TokenStream {
        let err_name = self.err_name_ident();
        let err_kind_name = self.err_kind_name_ident();
        let err_kind_name_str = self.module.err_kind_name();
        let err_cat_name = self.err_cat_name_ident();
        let private_mod = private_mod_ident();
        let error_names_mod = error_names_mod_ident();
        let error_displays_mod = error_displays_mod_ident();
        let err_kind_doc = doc_tokens(self.module.err_kind_doc());
        let category_max_comparison = self.category_max_comparison();
        let categories_mod = categories_mod_ident();
        let result_from_err_kind = if self.module.result_from_err_kind() {
            quote! {
                impl<T> ::core::convert::From<#err_kind_name> for ::core::result::Result<T, #err_name> {
                    #[inline]
                    fn from(v: #err_kind_name) -> Self {
                        ::core::result::Result::Err(::core::convert::Into::into(v))
                    }
                }
            }
        } else {
            TokenStream::default()
        };

        let err_kind_new_tokens = if self.bits.category == 0 {
            quote! {
                ::core::assert!(cat.0 == #private_mod::CAT_MAX);
                Self(::core::num::NonZero::new(variant).unwrap())
            }
        } else {
            quote! {
                Self(::core::num::NonZero::new(cat.0 << #private_mod::VAR_BITS | variant).unwrap())
            }
        };

        let cat_value_tokens = if self.bits.category == 0 {
            quote! { #private_mod::CAT_MAX }
        } else {
            quote! { (self.value() & #private_mod::CAT_MASK) >> #private_mod::VAR_BITS }
        };

        let hole_check = if self.module.has_error_holes() {
            quote! { && !#error_names_mod::A_[cat as usize][variant as usize].is_empty() }
        } else {
            TokenStream::default()
        };
        let own_from_value_tokens = quote! {
            if cat #category_max_comparison #private_mod::CAT_MAX && variant != 0 && variant <= #private_mod::VAR_MAXES[cat as usize] #hole_check {
                ::core::num::NonZero::new(value).map(Self)
            } else {
                ::core::option::Option::None
            }
        };
        let single_hole_check = if self.module.has_error_holes() {
            quote! { && !#error_names_mod::A_[0][value as usize].is_empty() }
        } else {
            TokenStream::default()
        };
        let from_value_tokens = if self.bits.category == 0 {
            quote! {
                if value <= #private_mod::VAR_MAXES[0] #single_hole_check {
                    ::core::num::NonZero::new(value).map(Self)
                } else {
                    ::core::option::Option::None
                }
            }
        } else if self.module.has_wrapped_categories() {
            let arms = self.wrapped_categories().map(|(c, w)| {
                let cat_ident = format_ident!("{}", c.ident_name());
                let kind_type = type_path_tokens(&w.kind_type);
                quote! {
                    #categories_mod::#cat_ident => {
                        Self::wrapped_kind::<#kind_type>(variant)?;
                        ::core::num::NonZero::new(value).map(Self)
                    }
                }
            });
            quote! {
                let cat = value >> #private_mod::VAR_BITS;
                let variant = value & #private_mod::VAR_MASK;
                match #err_cat_name::new(cat) {
                    #(#arms)*
                    _ => {
                        #own_from_value_tokens
                    }
                }
            }
        } else {
            quote! {
                let cat = value >> #private_mod::VAR_BITS;
                let variant = value & #private_mod::VAR_MASK;
                #own_from_value_tokens
            }
        };

        let own_name_tokens = quote! {
            #error_names_mod::A_[self.category_value() as usize][self.variant_value() as usize]
        };
        let name_tokens = if self.module.has_wrapped_categories() {
            let arms = self.wrapped_categories().map(|(c, w)| {
                let cat_ident = format_ident!("{}", c.ident_name());
                let kind_type = type_path_tokens(&w.kind_type);
                quote! {
                    #categories_mod::#cat_ident => tighterror::Kind::name(&self.wrapped::<#kind_type>().unwrap()),
                }
            });
            quote! {
                match self.category() {
                    #(#arms)*
                    _ => #own_name_tokens,
                }
            }
        } else {
            own_name_tokens
        };

        let wrapped_tokens = self.error_kind_wrapped_tokens();
        let wrapped_impls = self.error_kind_wrapped_impls();
        let io_kind_tokens = self.error_kind_io_kind_tokens();
        let io_impl = self.error_kind_io_impl();
        let allow_deprecated = allow_deprecated_tokens(
            self.module
                .categories
                .iter()
                .any(|c| c.is_deprecated() && (c.wrapped.is_some() || c.io_error())),
        );

        quote! {
            #err_kind_doc
            #[derive(
                ::core::marker::Copy,
                ::core::clone::Clone,
                ::core::cmp::Eq,
                ::core::cmp::PartialEq,
                ::core::cmp::Ord,
                ::core::cmp::PartialOrd,
                ::core::hash::Hash
            )]
            #[repr(transparent)]
            pub struct #err_kind_name(::core::num::NonZero<#private_mod::R>);

            #allow_deprecated
            impl #err_kind_name {
                const fn new(cat: #err_cat_name, variant: #private_mod::R) -> Self {
                    #err_kind_new_tokens
                }

                #wrapped_tokens

                #[inline]
                fn category_value(&self) -> #private_mod::R {
                    #cat_value_tokens
                }

                #[inline]
                fn variant_value(&self) -> #private_mod::R {
                    self.value() & #private_mod::VAR_MASK
                }

                #[doc = " Returns the error category."]
                #[inline]
                pub fn category(&self) -> #err_cat_name {
                    #err_cat_name::new(self.category_value())
                }

                #[doc = " Returns the error kind name."]
                #[inline]
                pub fn name(&self) -> &'static str {
                    #name_tokens
                }

                #[inline]
                fn display(&self) -> &'static str {
                    #error_displays_mod::A_[self.category_value() as usize][self.variant_value() as usize]
                }

                #[doc = " Returns the error kind value as the underlying Rust type."]
                #[inline]
                pub fn value(&self) -> #private_mod::R {
                    self.0.get()
                }

                #[doc = " Creates an error kind from a raw value of the underlying Rust type."]
                #[inline]
                pub fn from_value(value: #private_mod::R) -> ::core::option::Option<Self> {
                    #from_value_tokens
                }

                #io_kind_tokens
            }

            impl tighterror::Kind for #err_kind_name {
                type R = #private_mod::R;
                type Category = #err_cat_name;

                const BITS: usize = #private_mod::KIND_BITS;

                #[inline]
                fn category(&self) -> Self::Category {
                    self.category()
                }

                #[inline]
                fn name(&self) -> &'static str {
                    self.name()
                }

                #[inline]
                fn value(&self) -> Self::R {
                    self.value()
                }

                #[inline]
                fn from_value(value: Self::R) -> ::core::option::Option<Self> {
                    Self::from_value(value)
                }
            }

            impl ::core::fmt::Display for #err_kind_name {
                #[inline]
                fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                    f.pad(self.name())
                }
            }

            impl ::core::fmt::Debug for #err_kind_name {
                #[inline]
                fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                    f.debug_struct(#err_kind_name_str)
                        .field("cat", &#private_mod::Ident(self.category().name()))
                        .field("var", &#private_mod::Ident(self.name()))
                        .field("val", &self.0)
                        .finish()
                }
            }

            #result_from_err_kind
            #wrapped_impls
            #io_impl
        }
    }

    fn wrapped_categories(&self) -> impl Iterator<Item = (&CategorySpec, &WrappedSpec)> {
        self.module
            .categories
            .iter()
            .filter_map(|c| c.wrapped.as_ref().map(|w| (c, w)))
    }

    fn own_categories(&self) -> impl Iterator<Item = &CategorySpec> {
        self.module
            .categories
            .iter()
            .filter(|c| c.wrapped.is_none())
    }

    fn has_own_kinds(&self) -> bool {
        self.own_categories().next().is_some()
    }

    fn error_kind_wrapped_tokens(&self) -> TokenStream {
        if !self.module.has_wrapped_categories() {
            return TokenStream::default();
        }
        let private_mod = private_mod_ident();
        let n_wrapped = Literal::usize_unsuffixed(self.wrapped_categories().count());
        let bits_iter = self.wrapped_categories().map(|(_, w)| {
            let kind_type = type_path_tokens(&w.kind_type);
            quote! { <#kind_type as tighterror::Kind>::BITS }
        });
        quote! {
            const WRAPPED_BITS: [usize; #n_wrapped] = [#(#bits_iter),*];

            #[inline]
            fn wrapped_kind<K>(variant: #private_mod::R) -> ::core::option::Option<K>
            where
                K: tighterror::Kind,
                K::R: ::core::convert::TryFrom<#private_mod::R>,
            {
                <K::R as ::core::convert::TryFrom<#private_mod::R>>::try_from(variant)
                    .ok()
                    .and_then(K::from_value)
            }

            #[doc = " Returns the wrapped error kind of type `K`, or `None` for a kind of another category."]
            #[inline]
            pub fn wrapped<K>(&self) -> ::core::option::Option<K>
            where
                Self: tighterror::Wraps<K>,
                K: tighterror::Kind,
                K::R: ::core::convert::TryFrom<#private_mod::R>,
            {
                if self.category() == <Self as tighterror::Wraps<K>>::CATEGORY {
                    Self::wrapped_kind(self.variant_value())
                } else {
                    ::core::option::Option::None
                }
            }
        }
    }

    fn error_kind_wrapped_impls(&self) -> TokenStream {
        let err_kind_name = self.err_kind_name_ident();
        let err_cat_name = self.err_cat_name_ident();
        let categories_mod = categories_mod_ident();
        let private_mod = private_mod_ident();
        let mut tokens = TokenStream::default();
        for (c, w) in self.wrapped_categories() {
            let cat_ident = format_ident!("{}", c.ident_name());
            let kind_type = type_path_tokens(&w.kind_type);
            let allow_deprecated = allow_deprecated_tokens(c.is_deprecated());
            tokens = quote! {
                #tokens

                #allow_deprecated
                impl tighterror::Wraps<#kind_type> for #err_kind_name {
                    const CATEGORY: #err_cat_name = #categories_mod::#cat_ident;
                }

                #allow_deprecated
                impl ::core::convert::From<#kind_type> for #err_kind_name {
                    #[inline]
                    fn from(k: #kind_type) -> Self {
                        Self::new(#categories_mod::#cat_ident, tighterror::Kind::value(&k) as #private_mod::R)
                    }
                }
            };
        }
        tokens
    }

    fn error_kind_io_kind_tokens(&self) -> TokenStream {
        let Some(c) = self.module.io_category() else {
            return TokenStream::default();
        };
        let arms = c.errors.iter().map(|e| {
            let kind_const = self.err_kind_const_path(c, e);
            let io_kind = format_ident!("{}", e.variant_name());
            quote! { #kind_const => ::core::option::Option::Some(::std::io::ErrorKind::#io_kind), }
        });
        quote! {
            #[doc = " Returns the kind of an I/O error, or `None` for a kind of another category."]
            pub fn io_kind(&self) -> ::core::option::Option<::std::io::ErrorKind> {
                match *self {
                    #(#arms)*
                    _ => ::core::option::Option::None,
                }
            }
        }
    }

    fn error_kind_io_impl(&self) -> TokenStream {
        let Some(c) = self.module.io_category() else {
            return TokenStream::default();
        };
        let err_kind_name = self.err_kind_name_ident();
        let (other, known): (Vec<_>, Vec<_>) = c.errors.iter().partition(|e| e.name == IO_OTHER);
        let arms = known.iter().map(|e| {
            let kind_const = self.err_kind_const_path(c, e);
            let io_kind = format_ident!("{}", e.variant_name());
            quote! { ::std::io::ErrorKind::#io_kind => #kind_const, }
        });
        let other = other.iter().map(|e| self.err_kind_const_path(c, e));
        let allow_deprecated = allow_deprecated_tokens(c.is_deprecated());
        quote! {
            #allow_deprecated
            impl ::core::convert::From<::std::io::ErrorKind> for #err_kind_name {
                fn from(k: ::std::io::ErrorKind) -> Self {
                    match k {
                        #(#arms)*
                        #(_ => #other,)*
                    }
                }
            }
        }
    }

    fn error_io_impl(&self) -> TokenStream {
        if self.module.io_category().is_none() {
            return TokenStream::default();
        }
        let err_name = self.err_name_ident();
        quote! {
            impl ::core::convert::From<::std::io::Error> for #err_name {
                #[inline]
                fn from(e: ::std::io::Error) -> Self {
                    Self(::core::convert::Into::into(e.kind()))
                }
            }
        }
    }

    fn error_tokens(&self) -> TokenStream {
        let err_name = self.err_name_ident();
        let err_kind_name = self.err_kind_name_ident();
        let err_cat_name = self.err_cat_name_ident();
        let err_doc = doc_tokens(self.module.err_doc());
        let private_mod = private_mod_ident();
        let categories_mod = categories_mod_ident();
        let own_display_tokens = quote! { f.pad(self.kind().display()) };
        let display_tokens = if self.module.has_wrapped_categories() {
            let arms = self.wrapped_categories().map(|(c, w)| {
                let cat_ident = format_ident!("{}", c.ident_name());
                let error_type = type_path_tokens(&w.error_type);
                let kind_type = type_path_tokens(&w.kind_type);
                quote! {
                    #categories_mod::#cat_ident => {
                        let e = <#error_type as ::core::convert::From<#kind_type>>::from(self.0.wrapped().unwrap());
                        ::core::fmt::Display::fmt(&e, f)
                    }
                }
            });
            quote! {
                match self.category() {
                    #(#arms)*
                    _ => #own_display_tokens,
                }
            }
        } else {
            own_display_tokens
        };
        let allow_deprecated =
            allow_deprecated_tokens(self.wrapped_categories().any(|(c, _)| c.is_deprecated()));
        let mut wrapped_impls = TokenStream::default();
        for (_, w) in self.wrapped_categories() {
            let error_type = type_path_tokens(&w.error_type);
            let kind_type = type_path_tokens(&w.kind_type);
            wrapped_impls = quote! {
                #wrapped_impls

                const _: fn(&#error_type) -> #kind_type = <#error_type as tighterror::Error>::kind;

                impl ::core::convert::From<#error_type> for #err_name {
                    #[inline]
                    fn from(e: #error_type) -> Self {
                        Self(::core::convert::Into::into(tighterror::Error::kind(&e)))
                    }
                }
            };
        }
        let io_impl = self.error_io_impl();
        let result_from_err = if self.module.result_from_err() {
            quote! {
                impl<T> ::core::convert::From<#err_name> for ::core::result::Result<T, #err_name> {
                    #[inline]
                    fn from(err: #err_name) -> Self {
                        ::core::result::Result::Err(err)
                    }
                }
            }
        } else {
            TokenStream::default()
        };
        let error_trait = if self.module.error_trait() {
            quote! {
                impl ::core::error::Error for #err_name {}
            }
        } else {
            TokenStream::default()
        };
        quote! {
            #err_doc
            #[derive(::core::fmt::Debug)]
            #[repr(transparent)]
            pub struct #err_name(#err_kind_name);

            impl #err_name {
                #[doc = " Returns the error kind."]
                #[inline]
                pub fn kind(&self) -> #err_kind_name {
                    self.0
                }

                #[doc = " Returns the error category."]
                #[inline]
                pub fn category(&self) -> #err_cat_name {
                    self.0.category()
                }

                #[doc = " Returns the error origin location."]
                #[inline]
                pub fn location(&self) -> tighterror::Location {
                    tighterror::Location::undefined()
                }
            }

            impl tighterror::Error for #err_name {
                type R = #private_mod::R;
                type Category = #err_cat_name;
                type Kind = #err_kind_name;

                #[inline]
                fn kind(&self) -> Self::Kind {
                    self.kind()
                }

                #[inline]
                fn location(&self) -> tighterror::Location {
                    self.location()
                }
            }

            impl ::core::convert::From<#err_kind_name> for #err_name {
                #[inline]
                fn from(kind: #err_kind_name) -> Self {
                    Self(kind)
                }
            }

            #allow_deprecated
            impl ::core::fmt::Display for #err_name {
                #[inline]
                fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                    #display_tokens
                }
            }

            impl ::core::cmp::PartialEq for #err_name {
                #[doc = " Checks equality based on the error kind only."]
                #[inline]
                fn eq(&self, other: &#err_name) -> bool {
                    self.0 == other.0
                }
            }

            #result_from_err
            #error_trait
            #wrapped_impls
            #io_impl
        }
    }

    fn category_types_tokens(&self) -> TokenStream {
        let mut tokens = TokenStream::default();
        for c in self.module.category_type_categories() {
            let ct = self.category_type_tokens(c);
            tokens = quote! {
                #tokens
                #ct
            };
        }
        tokens
    }

    fn category_type_tokens(&self, c: &CategorySpec) -> TokenStream {
        let ident = format_ident!("{}", c.category_type_name());
        let lifetimes = c.lifetimes();
        let generics = generics_tokens(&lifetimes, &[]);
        let result_generics = generics_tokens(&lifetimes, &["T"]);
        let ty = quote! { #ident #generics };
        let err_name = self.err_name_ident();
        let err_kind_name = self.err_kind_name_ident();
        let err_cat_name = self.err_cat_name_ident();
        let private_mod = private_mod_ident();
        let categories_mod = categories_mod_ident();
        let cat_ident = format_ident!("{}", c.ident_name());
        let doc = doc_tokens(&format!("Error type of the {} category.", c.name));
        let deprecated = deprecated_tokens(c.deprecated.as_ref());
        let allow_deprecated = allow_deprecated_tokens(c.is_deprecated());
        let allow_deprecated_errors = allow_deprecated_tokens(c.has_deprecations());
        let variants = c.errors.iter().map(|e| {
            let doc = doc_tokens(self.module.err_kind_const_doc(c, e));
            let deprecated = deprecated_tokens(e.deprecated.as_ref());
            let variant = format_ident!("{}", e.variant_name());
            if e.fields.is_empty() {
                return quote! {
                    #deprecated
                    #doc
                    #variant
                };
            }
            let fields = e.fields.iter().map(|f| {
                let doc = doc_tokens(f.doc.as_deref().unwrap_or_default());
                let name = format_ident!("{}", f.name);
                let ty = field_type_tokens(&f.ty);
                quote! {
                    #doc
                    #name: #ty
                }
            });
            quote! {
                #deprecated
                #doc
                #variant {
                    #(#fields),*
                }
            }
        });
        let kind_arms = c.errors.iter().map(|e| {
            let variant = format_ident!("{}", e.variant_name());
            let kind = self.err_kind_const_path(c, e);
            if e.fields.is_empty() {
                quote! { Self::#variant => #kind }
            } else {
                quote! { Self::#variant { .. } => #kind }
            }
        });
        let (fmt_param, display) = self.category_type_display_tokens(c);
        let error_trait = if self.module.error_trait() {
            quote! {
                #allow_deprecated
                impl #generics ::core::error::Error for #ty {}
            }
        } else {
            TokenStream::default()
        };
        quote! {
            #doc
            #[derive(::core::fmt::Debug)]
            #[non_exhaustive]
            #[allow(clippy::enum_variant_names)]
            #deprecated
            pub enum #ty {
                #(#variants),*
            }

            #allow_deprecated_errors
            impl #generics #ty {
                #[doc = " Returns the error kind."]
                #[inline]
                pub fn kind(&self) -> #err_kind_name {
                    match self {
                        #(#kind_arms),*
                    }
                }

                #[doc = " Returns the error category."]
                #[inline]
                pub fn category(&self) -> #err_cat_name {
                    #categories_mod::#cat_ident
                }

                #[doc = " Returns the error kind name."]
                #[inline]
                pub fn name(&self) -> &'static str {
                    self.kind().name()
                }
            }

            #allow_deprecated
            impl #generics tighterror::Error for #ty {
                type R = #private_mod::R;
                type Category = #err_cat_name;
                type Kind = #err_kind_name;

                #[inline]
                fn kind(&self) -> #err_kind_name {
                    self.kind()
                }
            }

            #allow_deprecated_errors
            impl #generics ::core::fmt::Display for #ty {
                #[inline]
                fn fmt(&self, #fmt_param: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                    #display
                }
            }

            #allow_deprecated
            impl #generics ::core::convert::From<#ty> for #err_kind_name {
                #[inline]
                fn from(e: #ty) -> Self {
                    e.kind()
                }
            }

            #allow_deprecated
            impl #generics ::core::convert::From<#ty> for #err_name {
                #[inline]
                fn from(e: #ty) -> Self {
                    Self(e.kind())
                }
            }

            #allow_deprecated
            impl #result_generics ::core::convert::From<#ty> for ::core::result::Result<T, #ty> {
                #[inline]
                fn from(e: #ty) -> Self {
                    ::core::result::Result::Err(e)
                }
            }

            #allow_deprecated
            impl #result_generics ::core::convert::From<#ty> for ::core::result::Result<T, #err_name> {
                #[inline]
                fn from(e: #ty) -> Self {
                    ::core::result::Result::Err(::core::convert::Into::into(e))
                }
            }

            #error_trait
        }
    }

    fn category_type_display_tokens(&self, c: &CategorySpec) -> (Ident, TokenStream) {
        if c.errors.iter().all(|e| e.format.is_none()) {
            let f = format_ident!("f");
            return (f.clone(), quote! { #f.pad(self.kind().display()) });
        }
        let f = format_ident!("f_");
        let own_display = quote! { #f.pad(self.kind().display()) };
        let arms = c.errors.iter().filter_map(|e| {
            let format = e.format.as_deref()?;
            let variant = format_ident!("{}", e.variant_name());
            let names = format_args::named_args(format).expect("the parser checks formats");
            let mut bindings: Vec<TokenStream> = names
                .iter()
                .map(|n| {
                    let ident = format_ident!("{}", n);
                    quote! { #ident }
                })
                .collect();
            if names.len() < e.fields.len() {
                bindings.push(quote! { .. });
            }
            Some(quote! {
                Self::#variant { #(#bindings),* } => ::core::write!(#f, #format)
            })
        });
        let other = if c.errors.iter().any(|e| e.format.is_none()) {
            quote! { _ => #own_display, }
        } else {
            TokenStream::default()
        };
        let body = quote! {
            match self {
                #(#arms,)*
                #other
            }
        };
        (f, body)
    }

    fn err_kind_const_path(&self, c: &CategorySpec, e: &ErrorSpec) -> TokenStream {
        let kinds_mod = error_kinds_mod_ident();
        let add_cat_mod = !self.module.flat_kinds();
        let err_const = self.err_const_tokens(c, e, add_cat_mod);
        quote! { #kinds_mod::#err_const }
    }

    fn error_kind_constants_tokens(&self) -> TokenStream {
        let err_kinds_mod = error_kinds_mod_ident();
        let err_kind_name = self.err_kind_name_ident();
        let mut tokens = TokenStream::default();
        for c in self.own_categories() {
            let cat_tokens = self.error_kind_category_constants_tokens(c);
            if self.module.flat_kinds() {
                tokens = quote! {
                    #tokens
                    #cat_tokens
                };
            } else {
                let cat_mod_ident = format_ident!("{}", c.module_name());
                let cat_mod_doc = doc_tokens(&format!("{} category error kind constants.", c.name));
                tokens = quote! {
                    #tokens

                    #cat_mod_doc
                    pub mod #cat_mod_ident {
                        use super::_c;
                        use super::_EK;
                        #cat_tokens
                    }
                };
            }
        }

        let categories_mod = categories_mod_ident();
        let use_tokens = if self.has_own_kinds() {
            quote! {
                use super::#err_kind_name as _EK;
                use super::#categories_mod as _c;
            }
        } else {
            TokenStream::default()
        };
        let allow_deprecated =
            allow_deprecated_tokens(self.own_categories().any(|c| c.has_deprecations()));
        quote! {
            #[doc = " Error kind constants."]
            #allow_deprecated
            pub mod #err_kinds_mod {
                #use_tokens
                #tokens
            }
        }
    }

    fn error_kind_category_constants_tokens(&self, c: &CategorySpec) -> TokenStream {
        let mut tokens = TokenStream::default();
        for (n, e) in c.numbered_errors() {
            let cat_ident = format_ident!("{}", c.ident_name());
            let err_value = self.usize_to_repr_type_literal(n).unwrap();
            let err_ident = format_ident!("{}", e.name);
            let err_doc = doc_tokens(self.module.err_kind_const_doc(c, e));
            let deprecated = deprecated_tokens(c.error_deprecated(e));
            tokens = quote! {
                #tokens

                #deprecated
                #err_doc
                pub const #err_ident: _EK = _EK::new(_c::#cat_ident, #err_value);
            };
        }
        tokens
    }

    fn category_constants_tokens(&self) -> TokenStream {
        let err_cat_name = self.err_cat_name_ident();
        let mut tokens = quote! {};
        for (n, c) in self.module.numbered_categories() {
            let cat_value = self.usize_to_repr_type_literal(n).unwrap();
            let cat_name_upper_snake = format_ident!("{}", c.ident_name());
            let const_doc = doc_tokens(self.module.cat_const_doc(c));
            let deprecated = deprecated_tokens(c.deprecated.as_ref());
            let single = quote! {
                #deprecated
                #const_doc
                pub const #cat_name_upper_snake: _C = _C::new(#cat_value);
            };
            tokens = quote! {
                #tokens
                #single
            };
        }

        let categories_mod = categories_mod_ident();
        let allow_deprecated =
            allow_deprecated_tokens(self.module.categories.iter().any(|c| c.is_deprecated()));
        quote! {
            #[doc = " Error category constants."]
            #allow_deprecated
            pub mod #categories_mod {
                use super::#err_cat_name as _C;
                #tokens
            }
        }
    }

    fn test_tokens(&self) -> TokenStream {
        let tests_mod = tests_mod_ident();
        if self.opts.test {
            let test_tokens = self.test_tokens_impl();
            let allow_deprecated = allow_deprecated_tokens(self.module.has_deprecations());
            quote! {
                #[cfg(test)]
                #allow_deprecated
                mod #tests_mod {
                    use super::*;
                    #test_tokens
                }
            }
        } else {
            TokenStream::default()
        }
    }

    fn test_tokens_impl(&self) -> TokenStream {
        let ut_category_name = self.ut_category_name_tokens();
        let ut_category_display = self.ut_category_display();
        let ut_category_uniqueness = self.ut_category_uniqueness();
        let ut_category_values = self.ut_category_values();
        let ut_err_kind_name = self.ut_err_kind_name();
        let ut_err_kind_display = self.ut_err_kind_display();
        let ut_err_kind_uniqueness = self.ut_err_kind_uniqueness();
        let ut_err_kind_value_uniqueness = self.ut_err_kind_value_uniqueness();
        let ut_err_kind_category = self.ut_err_kind_category();
        let ut_err_kind_from_value = self.ut_err_kind_from_value();
        let ut_err_kind_holes = self.ut_err_kind_holes();
        let ut_err_display = self.ut_err_display();
        let ut_category_types = self.ut_category_types();
        let ut_category_types_display = self.ut_category_types_display();

        quote! {
            #ut_category_name
            #ut_category_display
            #ut_category_uniqueness
            #ut_category_values
            #ut_err_kind_name
            #ut_err_kind_display
            #ut_err_kind_uniqueness
            #ut_err_kind_value_uniqueness
            #ut_err_kind_category
            #ut_err_kind_from_value
            #ut_err_kind_holes
            #ut_err_display
            #ut_category_types
            #ut_category_types_display
        }
    }

    fn ut_category_name_tokens(&self) -> TokenStream {
        let categories_mod = categories_mod_ident();
        let check_cat_name_iter = self.module.categories.iter().map(|c| {
            let ident_name = c.ident_name();
            let ident = format_ident!("{}", ident_name);
            quote! {
                assert_eq!(#ident.name(), #ident_name);
                assert_eq!(tighterror::Category::name(&#ident), #ident_name)
            }
        });
        quote! {
            #[test]
            fn test_category_name() {
                use #categories_mod::*;
                #(#check_cat_name_iter);*
            }
        }
    }

    fn ut_category_display(&self) -> TokenStream {
        if self.spec.main.no_std() {
            return TokenStream::default();
        }
        let categories_mod = categories_mod_ident();
        let check_cat_display_iter = self.module.categories.iter().map(|c| {
            let ident_name = c.ident_name();
            let ident = format_ident!("{}", ident_name);
            quote! {
                assert_eq!(format!("{}", #ident), #ident_name);
            }
        });
        quote! {
            #[test]
            fn test_category_display() {
                use #categories_mod::*;
                #(#check_cat_display_iter)*
            }
        }
    }

    fn ut_category_uniqueness(&self) -> TokenStream {
        if self.spec.main.no_std() {
            return TokenStream::default();
        }
        let err_cat_name = self.err_cat_name_ident();
        let categories_mod = categories_mod_ident();
        let cat_arr = self.ut_cat_arr();
        let n_categories = self.n_categories_literal();
        quote! {
            #[test]
            fn test_category_uniqueness() {
                use #categories_mod::*;
                use ::std::collections::HashSet;
                let cats: [#err_cat_name; #n_categories] = #cat_arr;
                let set: HashSet<#err_cat_name> = cats.iter().copied().collect();
                assert_eq!(set.len(), #n_categories);
            }
        }
    }

    fn ut_category_values(&self) -> TokenStream {
        let err_cat_name = self.err_cat_name_ident();
        let categories_mod = categories_mod_ident();
        let cat_arr = self.ut_cat_arr();
        let n_categories = Literal::usize_unsuffixed(self.module.categories.len());
        let category_max = Literal::usize_unsuffixed(self.module.category_max());
        let comparison = self.category_max_comparison();
        quote! {
            #[test]
            fn test_category_values() {
                use #categories_mod::*;
                let cats: [#err_cat_name; #n_categories] = #cat_arr;
                for c in cats {
                    assert!(c.0 #comparison #category_max);
                }
            }
        }
    }

    fn ut_err_kind_name(&self) -> TokenStream {
        let use_kinds = self.ut_use_kinds();
        let iter = self.module.categories.iter().map(|c| {
            let ec_iter = c.errors.iter().map(|e| {
                let name = e.name.as_str();
                let add_cat_mod = !self.module.flat_kinds();
                let ident = self.err_const_tokens(c, e, add_cat_mod);
                quote! {
                    assert_eq!(#ident.name(), #name);
                    assert_eq!(tighterror::Kind::name(&#ident), #name);
                }
            });
            quote! {
                #(#ec_iter)*
            }
        });
        quote! {
            #[test]
            fn test_err_kind_name() {
                #use_kinds
                #(#iter)*
            }
        }
    }

    fn ut_err_kind_display(&self) -> TokenStream {
        if self.spec.main.no_std() {
            return TokenStream::default();
        }
        let use_kinds = self.ut_use_kinds();
        let iter = self.module.categories.iter().map(|c| {
            let ec_iter = c.errors.iter().map(|e| {
                let name = e.name.as_str();
                let add_cat_mod = !self.module.flat_kinds();
                let ident = self.err_const_tokens(c, e, add_cat_mod);
                quote! {
                    assert_eq!(format!("{}", #ident), #name);
                }
            });
            quote! {
                #(#ec_iter)*
            }
        });
        quote! {
            #[test]
            fn test_err_kind_display() {
                #use_kinds
                #(#iter)*
            }
        }
    }

    fn ut_err_kind_uniqueness(&self) -> TokenStream {
        if self.spec.main.no_std() {
            return TokenStream::default();
        }
        let err_kind_name = self.err_kind_name_ident();
        let use_kinds = self.ut_use_kinds();
        let err_kind_arr = self.ut_err_kind_arr();
        let n_errors =
            Literal::usize_unsuffixed(self.module.categories.iter().map(|c| c.errors.len()).sum());
        quote! {
            #[test]
            fn test_err_kind_uniqueness() {
                #use_kinds
                use ::std::collections::HashSet;
                let errs: [#err_kind_name; #n_errors] = #err_kind_arr;
                let set: HashSet<#err_kind_name> = errs.iter().copied().collect();
                assert_eq!(set.len(), #n_errors);
            }
        }
    }

    fn ut_err_kind_value_uniqueness(&self) -> TokenStream {
        if self.spec.main.no_std() {
            return TokenStream::default();
        }
        let err_kind_name = self.err_kind_name_ident();
        let use_kinds = self.ut_use_kinds();
        let private_mod = private_mod_ident();
        let err_kind_arr = self.ut_err_kind_arr();
        let n_errors =
            Literal::usize_unsuffixed(self.module.categories.iter().map(|c| c.errors.len()).sum());
        quote! {
            #[test]
            fn test_err_kind_value_uniqueness() {
                #use_kinds
                use ::std::collections::HashSet;
                let errs: [#err_kind_name; #n_errors] = #err_kind_arr;
                let set: HashSet<#private_mod::R> = errs.iter().map(|ec| ec.value()).collect();
                assert_eq!(set.len(), #n_errors);
            }
        }
    }

    fn ut_err_kind_category(&self) -> TokenStream {
        let categories_mod = categories_mod_ident();
        let use_kinds = self.ut_use_kinds();
        let iter = self.module.categories.iter().map(|c| {
            let err_iter = c.errors.iter().map(|e| {
                let add_cat_mod = !self.module.flat_kinds();
                let ident = self.err_const_tokens(c, e, add_cat_mod);
                let cat_ident = format_ident!("{}", c.ident_name());
                quote! {
                    assert_eq!(#ident.category(), #categories_mod::#cat_ident);
                }
            });
            quote! {
                #(#err_iter)*
            }
        });
        quote! {
            #[test]
            fn test_err_kind_category() {
                #use_kinds
                #(#iter)*
            }
        }
    }

    fn ut_err_kind_from_value(&self) -> TokenStream {
        let err_kind_name = self.err_kind_name_ident();
        let use_kinds = self.ut_use_kinds();
        let iter = self.module.categories.iter().map(|c| {
            let err_iter = c.errors.iter().map(|e| {
                let add_cat_mod = !self.module.flat_kinds();
                let ident = self.err_const_tokens(c, e, add_cat_mod);
                quote! {
                    assert_eq!(#err_kind_name::from_value(#ident.value()).unwrap(), #ident);
                }
            });
            quote! {
                #(#err_iter)*
            }
        });
        quote! {
            #[test]
            fn test_err_kind_from_value() {
                #use_kinds
                #(#iter)*
            }
        }
    }

    fn ut_err_kind_holes(&self) -> TokenStream {
        let has_category_holes = self.module.category_max() + 1 != self.module.categories.len();
        if !has_category_holes && !self.module.has_error_holes() {
            return TokenStream::default();
        }
        let err_kind_name = self.err_kind_name_ident();
        let err_cat_name = self.err_cat_name_ident();
        let private_mod = private_mod_ident();
        let categories_mod = categories_mod_ident();
        let cat_numbers_iter = self
            .module
            .numbered_categories()
            .map(|(n, _)| self.usize_to_repr_type_literal(n).unwrap());
        let n_categories = self.n_categories_literal();
        let category_holes = if has_category_holes {
            quote! {
                let numbers: [#private_mod::R; #n_categories] = [#(#cat_numbers_iter),*];
                for c in 0..=#private_mod::CAT_MAX {
                    if !numbers.contains(&c) {
                        let value = c << #private_mod::VAR_BITS | 1;
                        assert!(#err_kind_name::from_value(value).is_none());
                    }
                }
            }
        } else {
            TokenStream::default()
        };
        let error_holes_iter = self
            .own_categories()
            .filter(|c| c.has_error_holes())
            .map(|c| {
                let cat_ident = format_ident!("{}", c.ident_name());
                let n_errors = Literal::usize_unsuffixed(c.errors.len());
                let numbers_iter = c
                    .numbered_errors()
                    .map(|(n, _)| self.usize_to_repr_type_literal(n).unwrap());
                quote! {
                    let numbers: [#private_mod::R; #n_errors] = [#(#numbers_iter),*];
                    let cat: #err_cat_name = #categories_mod::#cat_ident;
                    for v in 1..=#private_mod::VAR_MAXES[cat.0 as usize] {
                        let value = #err_kind_name::new(cat, v).value();
                        assert_eq!(#err_kind_name::from_value(value).is_some(), numbers.contains(&v));
                    }
                }
            });
        quote! {
            #[test]
            fn test_err_kind_holes() {
                #category_holes
                #(#error_holes_iter)*
            }
        }
    }

    fn ut_err_display(&self) -> TokenStream {
        if self.spec.main.no_std() {
            return TokenStream::default();
        }
        let err_name = self.err_name_ident();
        let use_kinds = self.ut_use_kinds();
        let iter = self.module.categories.iter().map(|c| {
            let err_iter = c.errors.iter().map(|e| {
                let add_cat_mod = !self.module.flat_kinds();
                let err_ident = self.err_const_tokens(c, e, add_cat_mod);
                let display = if let Some(ref d) = e.display {
                    d.as_str()
                } else {
                    e.name.as_str()
                };
                quote! {
                    assert_eq!(format!("{}", #err_name::from(#err_ident)), #display);
                }
            });
            quote! {
                #(#err_iter)*
            }
        });
        quote! {
            #[test]
            fn test_err_display() {
                #use_kinds
                #(#iter)*
            }
        }
    }

    fn ut_category_types(&self) -> TokenStream {
        if self.module.category_type_categories().next().is_none() {
            return TokenStream::default();
        }
        let err_name = self.err_name_ident();
        let err_kind_name = self.err_kind_name_ident();
        let categories_mod = categories_mod_ident();
        let iter = self.module.category_type_categories().map(|c| {
            let ident = format_ident!("{}", c.category_type_name());
            let cat_ident = format_ident!("{}", c.ident_name());
            let err_iter = c.errors.iter().filter(|e| e.fields.is_empty()).map(|e| {
                let variant = format_ident!("{}", e.variant_name());
                let kind = self.err_kind_const_path(c, e);
                let name = e.name.as_str();
                quote! {
                    assert_eq!(#ident::#variant.kind(), #kind);
                    assert_eq!(#ident::#variant.category(), #categories_mod::#cat_ident);
                    assert_eq!(#ident::#variant.name(), #name);
                    assert_eq!(#err_kind_name::from(#ident::#variant), #kind);
                    assert_eq!(#err_name::from(#ident::#variant).kind(), #kind);
                }
            });
            quote! {
                #(#err_iter)*
            }
        });
        quote! {
            #[test]
            fn test_category_types() {
                #(#iter)*
            }
        }
    }

    fn ut_category_types_display(&self) -> TokenStream {
        if self.spec.main.no_std() || self.module.category_type_categories().next().is_none() {
            return TokenStream::default();
        }
        let iter = self.module.category_type_categories().map(|c| {
            let ident = format_ident!("{}", c.category_type_name());
            let err_iter = c.errors.iter().filter(|e| e.fields.is_empty()).map(|e| {
                let variant = format_ident!("{}", e.variant_name());
                let display = e.display.as_deref().unwrap_or(e.name.as_str());
                quote! {
                    assert_eq!(format!("{}", #ident::#variant), #display);
                }
            });
            quote! {
                #(#err_iter)*
            }
        });
        quote! {
            #[test]
            fn test_category_types_display() {
                #(#iter)*
            }
        }
    }

    fn ut_use_kinds(&self) -> TokenStream {
        if self.has_own_kinds() {
            let err_kinds_mod = error_kinds_mod_ident();
            quote! { use #err_kinds_mod::*; }
        } else {
            TokenStream::default()
        }
    }

    fn err_cat_name_ident(&self) -> Ident {
        format_ident!("{}", self.module.err_cat_name())
    }

    fn err_name_ident(&self) -> Ident {
        format_ident!("{}", self.module.err_name())
    }

    fn err_kind_name_ident(&self) -> Ident {
        format_ident!("{}", self.module.err_kind_name())
    }

    fn usize_to_repr_type_literal(&self, v: usize) -> Result<Literal, TryFromIntError> {
        match self.bits.repr_type {
            ReprType::U8 => {
                let v: u8 = u8::try_from(v)?;
                Ok(Literal::u8_unsuffixed(v))
            }
            ReprType::U16 => {
                let v: u16 = u16::try_from(v)?;
                Ok(Literal::u16_unsuffixed(v))
            }
            ReprType::U32 => {
                let v: u32 = u32::try_from(v)?;
                Ok(Literal::u32_unsuffixed(v))
            }
            ReprType::U64 => {
                let v: u64 = u64::try_from(v)?;
                Ok(Literal::u64_unsuffixed(v))
            }
        }
    }

    fn category_max_comparison(&self) -> TokenStream {
        let category_max = self.module.category_max();
        TokenStream::from_str(if category_max == 0 { "==" } else { "<=" }).unwrap()
    }

    fn ut_cat_arr(&self) -> TokenStream {
        let cat_iter = self
            .module
            .categories
            .iter()
            .map(|c| format_ident!("{}", c.ident_name()));
        quote! {
            [#(#cat_iter),*]
        }
    }

    fn err_const_tokens(&self, c: &CategorySpec, e: &ErrorSpec, add_cat_mod: bool) -> TokenStream {
        let err_ident = format_ident!("{}", e.name);
        let cat_mod_ident = format_ident!("{}", c.module_name());
        if add_cat_mod {
            quote! {
                #cat_mod_ident::#err_ident
            }
        } else {
            quote! {
                #err_ident
            }
        }
    }

    fn n_category_slots_literal(&self) -> Literal {
        Literal::usize_unsuffixed(self.module.category_max() + 1)
    }

    fn n_categories_literal(&self) -> Literal {
        Literal::usize_unsuffixed(self.module.categories.len())
    }

    fn ut_err_kind_arr_impl(&self, add_cat_mod: bool) -> TokenStream {
        let iter = self.own_categories().map(|c| {
            let iter = c
                .errors
                .iter()
                .map(|e| self.err_const_tokens(c, e, add_cat_mod));
            quote! {
                #(#iter),*
            }
        });

        quote! {
            [#(#iter),*]
        }
    }

    fn ut_err_kind_arr(&self) -> TokenStream {
        let add_cat_mod = !self.module.flat_kinds();
        self.ut_err_kind_arr_impl(add_cat_mod)
    }

    fn module_doc_tokens(&self) -> TokenStream {
        if self.mod_doc {
            outer_doc_tokens(self.module.doc())
        } else {
            TokenStream::default()
        }
    }
}
