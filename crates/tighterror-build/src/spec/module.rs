use super::{CategorySpec, ErrorSpec, OverridableErrorSpec, ReprType, definitions::*, idents};

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ModuleSpec {
    /// The name of the module
    pub name: String,
    /// Module documentation
    pub doc: Option<String>,
    /// Error struct's documentation
    pub err_doc: Option<String>,
    /// ErrorKind struct's documentation
    pub err_kind_doc: Option<String>,
    /// A doc string for the ErrorCategory struct
    pub err_cat_doc: Option<String>,
    /// Add `impl From<Error> for Result`
    pub result_from_err: Option<bool>,
    /// Add `impl From<ErrorKind> for Result<T, Error>`
    pub result_from_err_kind: Option<bool>,
    /// Add `impl core::error::Error for Error`
    pub error_trait: Option<bool>,
    /// A custom name for the Error struct
    pub err_name: Option<String>,
    /// A custom name for the ErrorKind struct
    pub err_kind_name: Option<String>,
    /// A custom name for the ErrorCategory struct
    pub err_cat_name: Option<String>,
    pub oes: OverridableErrorSpec,
    /// Default for the categories: generate a category type
    pub category_type: Option<bool>,
    /// Place the error kind consts under `mod kind`
    /// and not under `mod kind::<category_mod>`.
    /// Requires all error names to be unique per module.
    pub flat_kinds: Option<bool>,
    /// The underlying type of the error kind
    pub repr: Option<ReprType>,
    pub variant_bits: Option<usize>,
    pub explicit_layout: Option<bool>,
    /// Module categories
    pub categories: Vec<CategorySpec>,
}

impl ModuleSpec {
    pub fn errors_iter(&self) -> ModuleSpecErrorIter<'_> {
        ModuleSpecErrorIter {
            categories: self.categories.iter(),
            errors: [].iter(),
        }
    }

    pub fn has_wrapped_categories(&self) -> bool {
        self.categories.iter().any(|c| c.wrapped.is_some())
    }

    pub fn error_number_max_lower_bound(&self) -> Option<usize> {
        self.categories
            .iter()
            .map(|c| match c.wrapped {
                Some(_) => FIRST_ERROR_NUMBER,
                None => c.error_number_max(),
            })
            .max()
    }

    pub fn numbered_categories(&self) -> impl Iterator<Item = (usize, &CategorySpec)> {
        let mut next = FIRST_CATEGORY_NUMBER;
        self.categories.iter().map(move |c| {
            let n = c.number.unwrap_or(next);
            next = n + 1;
            (n, c)
        })
    }

    pub fn category_slots(&self) -> Vec<Option<&CategorySpec>> {
        let mut slots = vec![None; self.category_max() + 1];
        for (n, c) in self.numbered_categories() {
            slots[n] = Some(c);
        }
        slots
    }

    pub fn has_error_holes(&self) -> bool {
        self.categories
            .iter()
            .any(|c| c.wrapped.is_none() && c.has_error_holes())
    }

    pub fn err_doc(&self) -> &str {
        self.err_doc.as_deref().unwrap_or(DEFAULT_ERROR_STRUCT_DOC)
    }

    pub fn err_cat_doc(&self) -> &str {
        self.err_cat_doc
            .as_deref()
            .unwrap_or(DEFAULT_CATEGORY_STRUCT_DOC)
    }

    pub fn cat_const_doc<'a>(&'a self, c: &'a CategorySpec) -> &'a str {
        c.doc.as_deref().unwrap_or(DEFAULT_CATEGORY_CONST_DOC)
    }

    pub fn err_kind_const_doc<'a>(&self, c: &'a CategorySpec, e: &'a ErrorSpec) -> &'a str {
        if let Some(doc) = e.doc.as_deref() {
            return doc;
        }

        let dfd = e
            .oes
            .doc_from_display
            .or(c.oes.doc_from_display)
            .or(self.oes.doc_from_display)
            .unwrap_or(DEFAULT_DOC_FROM_DISPLAY);

        if dfd {
            e.display.as_deref().unwrap_or(DEFAULT_ERROR_KIND_CONST_DOC)
        } else {
            DEFAULT_ERROR_KIND_CONST_DOC
        }
    }

    pub fn err_kind_doc(&self) -> &str {
        self.err_kind_doc
            .as_deref()
            .unwrap_or(DEFAULT_ERROR_KIND_STRUCT_DOC)
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn doc(&self) -> &str {
        self.doc.as_deref().unwrap_or(DEFAULT_MODULE_DOC)
    }

    pub fn category_max(&self) -> usize {
        debug_assert!(!self.categories.is_empty());
        self.numbered_categories()
            .map(|(n, _)| n)
            .max()
            .unwrap_or(FIRST_CATEGORY_NUMBER)
    }

    pub fn result_from_err(&self) -> bool {
        self.result_from_err.unwrap_or(DEFAULT_ERR_INTO_RESULT)
    }

    pub fn result_from_err_kind(&self) -> bool {
        self.result_from_err_kind
            .unwrap_or(DEFAULT_ERR_KIND_INTO_RESULT)
    }

    pub fn error_trait(&self) -> bool {
        self.error_trait.unwrap_or(DEFAULT_ERROR_TRAIT)
    }

    pub fn err_name(&self) -> &str {
        self.err_name.as_deref().unwrap_or(idents::ERROR)
    }

    pub fn err_kind_name(&self) -> &str {
        self.err_kind_name.as_deref().unwrap_or(idents::ERROR_KIND)
    }

    pub fn err_cat_name(&self) -> &str {
        self.err_cat_name
            .as_deref()
            .unwrap_or(idents::ERROR_CATEGORY)
    }

    pub fn flat_kinds(&self) -> bool {
        self.flat_kinds.unwrap_or(DEFAULT_FLAT_KINDS)
    }

    pub fn explicit_layout(&self) -> bool {
        self.explicit_layout.unwrap_or(DEFAULT_EXPLICIT_LAYOUT)
    }

    pub fn cat_has_category_type(&self, c: &CategorySpec) -> bool {
        c.wrapped.is_none()
            && c.category_type
                .or(self.category_type)
                .unwrap_or(DEFAULT_CATEGORY_TYPE)
    }

    pub fn category_type_categories(&self) -> impl Iterator<Item = &CategorySpec> {
        self.categories
            .iter()
            .filter(|c| self.cat_has_category_type(c))
    }
}

pub struct ModuleSpecErrorIter<'a> {
    categories: std::slice::Iter<'a, CategorySpec>,
    errors: std::slice::Iter<'a, ErrorSpec>,
}

impl<'a> Iterator for ModuleSpecErrorIter<'a> {
    type Item = &'a ErrorSpec;

    fn next(&mut self) -> Option<Self::Item> {
        if let Some(e) = self.errors.next() {
            return Some(e);
        }
        loop {
            if let Some(c) = self.categories.next() {
                if c.errors.is_empty() {
                    continue;
                }
                self.errors = c.errors.iter();
                break self.errors.next();
            } else {
                break None;
            }
        }
    }
}
