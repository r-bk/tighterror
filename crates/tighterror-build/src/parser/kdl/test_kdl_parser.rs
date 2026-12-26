use crate::{
    coder::idents,
    errors::TbErrorKind,
    parser::{kdl::*, testing::log_init},
    spec::{
        CategorySpec, Deprecated, ErrorSpec, FieldSpec, MainSpec, ModuleSpec, OverridableErrorSpec,
        ReprType, Spec, WrappedSpec,
    },
};

fn error(name: &str) -> ErrorSpec {
    ErrorSpec {
        name: name.into(),
        ..Default::default()
    }
}

fn category(name: &str, errors: Vec<ErrorSpec>) -> CategorySpec {
    CategorySpec {
        name: name.into(),
        errors,
        ..Default::default()
    }
}

fn module(name: &str, categories: Vec<CategorySpec>) -> ModuleSpec {
    ModuleSpec {
        name: name.into(),
        categories,
        ..Default::default()
    }
}

fn spec(modules: Vec<ModuleSpec>) -> Spec {
    Spec {
        modules,
        ..Default::default()
    }
}

fn kind(s: &str) -> TbErrorKind {
    KdlParser::parse_str(s).unwrap_err().kind()
}

fn in_category(category_spec: &str, errors: &str) -> String {
    format!("module errors {{\n category General {{\n{category_spec}\n{errors}\n }}\n}}\n")
}

// Identifiers that fail the UpperCamel rules of type names, each with the
// error it must raise.
const BAD_TYPE_NAMES: [(&str, TbErrorKind); 7] = [
    ("notUpperCamelCase", BAD_IDENTIFIER_CASE),
    ("\"With Spaces\"", BAD_IDENTIFIER_CHARACTERS),
    ("\"\"", EMPTY_IDENTIFIER),
    ("\"  \"", BAD_IDENTIFIER_CHARACTERS),
    ("\" PaddedWithSpaces  \"", BAD_IDENTIFIER_CHARACTERS),
    ("Disallowed-Character-", BAD_IDENTIFIER_CHARACTERS),
    ("With_Underscore", BAD_IDENTIFIER_CHARACTERS),
];

fn with_module_spec(module_spec: &str) -> String {
    format!(
        "module errors {{\n spec {{ {module_spec} }}\n category General {{ error A_ERR }}\n}}\n"
    )
}

// Checks that a minimal specification, one module with one category of
// errors without settings, maps to the expected spec model.
#[test]
fn test_minimal() {
    log_init();

    // parse a spec with a single error node per error
    let s = "
module errors {
    category General {
        error BAD_FILE
        error BAD_ARG
    }
}
";
    let expected = spec(vec![module(
        "errors",
        vec![category(
            "General",
            vec![error("BAD_FILE"), error("BAD_ARG")],
        )],
    )]);

    // the names land in the module, category and errors
    assert_eq!(KdlParser::parse_str(s).unwrap(), expected);
}

// Checks the root `spec` settings and the rules for root nodes. It
// simulates file-wide settings, a misplaced or repeated root `spec`, and an
// unknown root node.
#[test]
fn test_root_spec() {
    log_init();

    // both root settings map to the main spec
    let s = "spec { output \"src/errors.rs\"; no-std #true }\n\
             module errors { category General { error BAD_FILE } }";
    let parsed = KdlParser::parse_str(s).unwrap();
    assert_eq!(
        parsed.main,
        MainSpec {
            output: Some("src/errors.rs".into()),
            no_std: Some(true),
        }
    );

    // the root spec must come first and only once
    let s = "module errors { category General { error BAD_FILE } }\nspec { no-std #true }";
    assert_eq!(kind(s), BAD_ROOT_LEVEL_KEYWORD);

    // an unknown root setting and an unknown root node are rejected
    let s = "spec { name \"x\" }\nmodule errors { category General { error BAD_FILE } }";
    assert_eq!(kind(s), BAD_OBJECT_ATTRIBUTE);
    assert_eq!(kind("errors { error BAD_FILE }"), BAD_ROOT_LEVEL_KEYWORD);

    // a specification needs a module
    assert_eq!(kind("spec { no-std #true }"), MISSING_ATTRIBUTE);
    assert_eq!(kind(""), MISSING_ATTRIBUTE);
}

// Checks that every module setting maps to its field. It simulates a module
// that sets all of them in its `spec` block.
#[test]
fn test_module_settings() {
    log_init();

    // set every module setting once
    let s = "
module errors {
    spec {
        doc \"Module doc.\"
        err-doc \"Error doc.\"
        err-kind-doc \"Kind doc.\"
        err-cat-doc \"Category doc.\"
        err-name MyError
        err-kind-name MyErrorKind
        err-cat-name MyErrorCategory
        result-from-err #false
        result-from-err-kind #false
        error-trait #false
        flat-kinds #false
        doc-from-display #true
        category-type #true
        repr u32
        variant-bits 4
        explicit-layout #false
    }
    category General {
        error BAD_FILE
    }
}
";
    let m = &KdlParser::parse_str(s).unwrap().modules[0];

    // each setting landed in its field
    assert_eq!(m.doc.as_deref(), Some("Module doc."));
    assert_eq!(m.err_doc.as_deref(), Some("Error doc."));
    assert_eq!(m.err_kind_doc.as_deref(), Some("Kind doc."));
    assert_eq!(m.err_cat_doc.as_deref(), Some("Category doc."));
    assert_eq!(m.err_name.as_deref(), Some("MyError"));
    assert_eq!(m.err_kind_name.as_deref(), Some("MyErrorKind"));
    assert_eq!(m.err_cat_name.as_deref(), Some("MyErrorCategory"));
    assert_eq!(m.result_from_err, Some(false));
    assert_eq!(m.result_from_err_kind, Some(false));
    assert_eq!(m.error_trait, Some(false));
    assert_eq!(m.flat_kinds, Some(false));
    assert_eq!(m.oes.doc_from_display, Some(true));
    assert_eq!(m.category_type, Some(true));
    assert_eq!(m.repr, Some(ReprType::U32));
    assert_eq!(m.variant_bits, Some(4));
    assert_eq!(m.explicit_layout, Some(false));
}

// Checks the values of the `repr` setting: the four unsigned integer types
// are accepted, quoted or not, and anything else is rejected.
#[test]
fn test_repr() {
    log_init();

    // every unsigned integer type is accepted
    for (name, repr) in [
        ("u8", ReprType::U8),
        ("u16", ReprType::U16),
        ("u32", ReprType::U32),
        ("u64", ReprType::U64),
    ] {
        let s = with_module_spec(&format!("repr {name}"));
        assert_eq!(
            KdlParser::parse_str(&s).unwrap().modules[0].repr,
            Some(repr)
        );
    }

    // a quoted name is the same string
    let s = with_module_spec("repr \"u16\"");
    assert_eq!(
        KdlParser::parse_str(&s).unwrap().modules[0].repr,
        Some(ReprType::U16)
    );

    // other types and other spellings are rejected
    for bad in ["i32", "u128", "usize", "U8"] {
        let s = with_module_spec(&format!("repr {bad}"));
        assert_eq!(kind(&s), BAD_ENUM_VALUE, "repr {bad}");
    }

    // values that are not strings are rejected
    for bad in ["8", "#true"] {
        let s = with_module_spec(&format!("repr {bad}"));
        assert_eq!(kind(&s), BAD_VALUE_TYPE, "repr {bad}");
    }
}

// Checks the category settings and that a category holds only errors.
#[test]
fn test_category_settings() {
    log_init();

    // set every category setting once
    let s = in_category(
        "spec { doc \"Category doc.\"; doc-from-display #true; category-type #true }",
        "error BAD_FILE",
    );
    let c = &KdlParser::parse_str(&s).unwrap().modules[0].categories[0];
    assert_eq!(c.doc.as_deref(), Some("Category doc."));
    assert_eq!(c.oes.doc_from_display, Some(true));
    assert_eq!(c.category_type, Some(true));

    // a module setting is unknown in a category
    let s = in_category("spec { flat-kinds #true }", "error BAD_FILE");
    assert_eq!(kind(&s), BAD_OBJECT_ATTRIBUTE);

    // a category without errors, or with a foreign node, is rejected
    assert_eq!(kind(&in_category("", "")), EMPTY_LIST);
    assert_eq!(kind(&in_category("", "module x")), BAD_OBJECT_ATTRIBUTE);
}

// A module with a category of its own errors, and a category `Text` with
// the given spec and child nodes.
fn with_wrapping_category(category_spec: &str, children: &str) -> String {
    format!(
        "module errors {{\n category General {{ error BAD_FILE }}\n category Text {{\n{category_spec}\n{children}\n }}\n}}\n"
    )
}

// Checks a category that wraps the error of another crate: it names both
// types, holds no errors, and has a category next to it. It simulates the
// specs that a crate wrapping the errors of another one writes.
#[test]
fn test_wrapped_category() {
    log_init();

    // both types, bare and quoted
    let s = with_wrapping_category(
        "spec { wrap-error-type text::Error; wrap-kind-type \"crate::text::ErrorKind\" }",
        "",
    );
    let m = &KdlParser::parse_str(&s).unwrap().modules[0];
    let expected = WrappedSpec {
        error_type: "text::Error".into(),
        kind_type: "crate::text::ErrorKind".into(),
    };
    assert_eq!(m.categories[1].wrapped, Some(expected));
    assert!(m.categories[1].errors.is_empty());
    assert_eq!(m.categories[0].wrapped, None);

    // one type without the other is rejected
    for spec in [
        "spec { wrap-error-type text::Error }",
        "spec { wrap-kind-type text::ErrorKind }",
    ] {
        assert_eq!(
            kind(&with_wrapping_category(spec, "")),
            MISSING_ATTRIBUTE,
            "{spec}"
        );
    }

    // a value that is not a type path is rejected
    for bad in ["\"text::\"", "\"text Error\"", "\"\"", "#true"] {
        let spec = format!("spec {{ wrap-error-type {bad}; wrap-kind-type text::ErrorKind }}");
        let expected = if bad == "#true" {
            BAD_VALUE_TYPE
        } else {
            BAD_NAME
        };
        assert_eq!(kind(&with_wrapping_category(&spec, "")), expected, "{bad}");
    }

    // errors, and defaults for errors, are rejected in a wrapping category
    let spec = "spec { wrap-error-type text::Error; wrap-kind-type text::ErrorKind }";
    let s = with_wrapping_category(spec, "error BAD_GLYPH");
    assert_eq!(kind(&s), BAD_OBJECT_ATTRIBUTE);
    for default in [
        "doc-from-display #true",
        "category-type #true",
        "category-type #false",
    ] {
        let spec = format!(
            "spec {{ wrap-error-type text::Error; wrap-kind-type text::ErrorKind; {default} }}"
        );
        assert_eq!(
            kind(&with_wrapping_category(&spec, "")),
            BAD_OBJECT_ATTRIBUTE,
            "{default}"
        );
    }

    // a module whose only category wraps is rejected
    let s = format!("module errors {{\n category Text {{ {spec} }}\n}}\n");
    assert_eq!(kind(&s), BAD_OBJECT_ATTRIBUTE);

    // a module of wrapping categories alone is accepted
    let s = format!(
        "module errors {{\n category Text {{ {spec} }}\n category Font {{ spec {{ wrap-error-type font::Error; wrap-kind-type font::ErrorKind }} }}\n}}\n"
    );
    assert_eq!(
        KdlParser::parse_str(&s).unwrap().modules[0]
            .categories
            .len(),
        2
    );

    // a type that two categories wrap is rejected
    for other in [
        "wrap-error-type text::Error; wrap-kind-type font::ErrorKind",
        "wrap-error-type font::Error; wrap-kind-type text::ErrorKind",
    ] {
        let s = format!(
            "module errors {{\n category Text {{ {spec} }}\n category Font {{ spec {{ {other} }} }}\n}}\n"
        );
        assert_eq!(kind(&s), NON_UNIQUE_NAME, "{other}");
    }
}

// Checks the error settings: `display` on the line or in `spec`, with
// `spec` taking precedence, a multi-line `doc`, and `doc-from-display`.
#[test]
fn test_error_settings() {
    log_init();

    // display on the error's line
    let s = in_category("", "error BAD_FILE display=\"Bad file.\"");
    let e = &KdlParser::parse_str(&s).unwrap().modules[0].categories[0].errors[0];
    assert_eq!(e.display.as_deref(), Some("Bad file."));

    // display in spec wins over display on the line
    let s = in_category(
        "",
        "error BAD_FILE display=\"Line.\" { spec { display \"Spec.\" } }",
    );
    let e = &KdlParser::parse_str(&s).unwrap().modules[0].categories[0].errors[0];
    assert_eq!(e.display.as_deref(), Some("Spec."));

    // a multi-line doc keeps its lines without the indentation
    let s = in_category(
        "",
        "error BAD_FILE {\n spec {\n  doc \"\"\"\n   First line.\n\n   Second line.\n   \"\"\"\n }\n}",
    );
    let e = &KdlParser::parse_str(&s).unwrap().modules[0].categories[0].errors[0];
    assert_eq!(e.doc.as_deref(), Some("First line.\n\nSecond line."));

    // doc-from-display as a bool
    let s = in_category("", "error A_ERR { spec { doc-from-display #true } }");
    let e = &KdlParser::parse_str(&s).unwrap().modules[0].categories[0].errors[0];
    assert_eq!(
        e.oes,
        OverridableErrorSpec {
            doc_from_display: Some(true),
        }
    );

    // a wrong value type and a repeated display are rejected
    let s = in_category("", "error A_ERR { spec { doc-from-display 1 } }");
    assert_eq!(kind(&s), BAD_VALUE_TYPE);
    let s = in_category("", "error A_ERR display=\"a\" display=\"b\"");
    assert_eq!(kind(&s), BAD_OBJECT_ATTRIBUTE);

    // a repeated display is rejected when one of the keys is quoted too
    let s = in_category("", "error A_ERR display=\"a\" \"display\"=\"b\"");
    assert_eq!(kind(&s), BAD_OBJECT_ATTRIBUTE);
}

// Checks the rules of `spec` blocks. It simulates the mistakes a writer can
// make with them.
#[test]
fn test_spec_rules() {
    log_init();

    // spec must be the first child, and only once
    let s = in_category("", "error A_ERR\nspec { doc \"x\" }");
    assert_eq!(kind(&s), BAD_OBJECT_ATTRIBUTE);
    let s = in_category("spec { doc \"x\" }\nspec { doc \"y\" }", "error A_ERR");
    assert_eq!(kind(&s), BAD_OBJECT_ATTRIBUTE);

    // spec takes no values of its own
    let s = in_category("spec doc=\"x\"", "error A_ERR");
    assert_eq!(kind(&s), BAD_OBJECT_ATTRIBUTE);

    // a setting takes exactly one plain value
    let s = in_category("spec { doc \"x\" \"y\" }", "error A_ERR");
    assert_eq!(kind(&s), BAD_VALUE_TYPE);
    let s = in_category("spec { doc }", "error A_ERR");
    assert_eq!(kind(&s), BAD_VALUE_TYPE);
    let s = in_category("spec { doc value=\"x\" }", "error A_ERR");
    assert_eq!(kind(&s), BAD_VALUE_TYPE);
    let s = in_category("spec { doc \"x\" { more } }", "error A_ERR");
    assert_eq!(kind(&s), BAD_OBJECT_ATTRIBUTE);

    // a setting repeated in one spec, or of the wrong type, is rejected
    let s = in_category("spec { doc \"x\"; doc \"y\" }", "error A_ERR");
    assert_eq!(kind(&s), BAD_OBJECT_ATTRIBUTE);
    let s = in_category("spec { doc-from-display \"yes\" }", "error A_ERR");
    assert_eq!(kind(&s), BAD_VALUE_TYPE);
}

// Checks the rules of node lines: one string name, and no properties other
// than an error's `display`. It also checks that type annotations are
// rejected.
#[test]
fn test_node_rules() {
    log_init();

    // a missing, repeated or non-string name is rejected
    assert_eq!(
        kind("module { category General { error A_ERR } }"),
        MISSING_ATTRIBUTE
    );
    assert_eq!(
        kind("module errors other { category General { error A_ERR } }"),
        BAD_OBJECT_ATTRIBUTE
    );
    assert_eq!(kind(&in_category("", "error 5")), BAD_VALUE_TYPE);

    // settings belong in spec, not on the node line
    assert_eq!(
        kind("module errors flat-kinds=#true { category General { error A_ERR } }"),
        BAD_OBJECT_ATTRIBUTE
    );
    assert_eq!(
        kind(&in_category("", "error A_ERR doc=\"x\"")),
        BAD_OBJECT_ATTRIBUTE
    );

    // type annotations on nodes and values are rejected
    assert_eq!(kind(&in_category("", "(t)error A_ERR")), BAD_VALUE_TYPE);
    assert_eq!(kind(&in_category("", "error (t)A_ERR")), BAD_VALUE_TYPE);

    // a module without categories, or with a foreign node, is rejected
    assert_eq!(kind("module errors"), EMPTY_LIST);
    assert_eq!(kind("module errors { error A_ERR }"), BAD_OBJECT_ATTRIBUTE);
}

// Checks that names follow their case rules and are unique where the
// layout requires it.
#[test]
fn test_names() {
    log_init();

    // each kind of name has its case
    assert_eq!(
        kind("module Errors { category General { error A_ERR } }"),
        BAD_NAME
    );
    assert_eq!(
        kind("module errors { category general { error A_ERR } }"),
        BAD_IDENTIFIER_CASE
    );
    assert_eq!(kind(&in_category("", "error a_err")), BAD_IDENTIFIER_CASE);
    assert_eq!(
        kind("module errors { spec { err-name myError }\n category General { error A_ERR } }"),
        BAD_IDENTIFIER_CASE
    );

    // module, category and error names must be unique
    let s = "module errors { category General { error A_ERR } }\n\
             module errors { category General { error A_ERR } }";
    assert_eq!(kind(s), NON_UNIQUE_NAME);
    let s =
        "module errors {\n category General { error A_ERR }\n category General { error B_ERR }\n}";
    assert_eq!(kind(s), NON_UNIQUE_NAME);
    assert_eq!(
        kind(&in_category("", "error A_ERR\nerror A_ERR")),
        NON_UNIQUE_NAME
    );

    // flat kinds, the default, need error names unique per module
    let s = "module errors {\n category One { error A_ERR }\n category Two { error A_ERR }\n}";
    assert_eq!(kind(s), NON_UNIQUE_NAME);
    let s = "module errors {\n spec { flat-kinds #false }\n category One { error A_ERR }\n category Two { error A_ERR }\n}";
    assert!(KdlParser::parse_str(s).is_ok());
}

// Checks that text which is not valid KDL is rejected as such.
#[test]
fn test_invalid_kdl() {
    log_init();

    // an unclosed block and an unclosed string
    assert_eq!(kind("module errors {"), BAD_KDL);
    assert_eq!(
        kind(&in_category("", "error A_ERR display=\"open")),
        BAD_KDL
    );
}

// Checks the rules of module, category and error names beyond their case:
// empty names, foreign characters and the module name's lower snake case.
#[test]
fn test_name_rules() {
    log_init();

    // a module name is lower snake case and not empty
    for good in ["errors", "my_errors"] {
        let s = format!("module {good} {{ category General {{ error A_ERR }} }}");
        assert_eq!(KdlParser::parse_str(&s).unwrap().modules[0].name(), good);
    }
    for bad in ["\"\"", "My_Errors", "ERRORS"] {
        let s = format!("module {bad} {{ category General {{ error A_ERR }} }}");
        assert_eq!(kind(&s), BAD_NAME, "{bad}");
    }

    // a category name follows the type name rules
    for (bad, k) in BAD_TYPE_NAMES {
        let s = format!("module errors {{ category {bad} {{ error A_ERR }} }}");
        assert_eq!(kind(&s), k, "{bad}");
    }

    // an error name is upper snake case without foreign characters
    for (bad, k) in [
        ("\"\"", EMPTY_IDENTIFIER),
        ("\"  \"", BAD_IDENTIFIER_CHARACTERS),
        ("camelCase", BAD_IDENTIFIER_CASE),
        ("\"With Spaces\"", BAD_IDENTIFIER_CHARACTERS),
        ("With-Dashes", BAD_IDENTIFIER_CHARACTERS),
        ("UpperCamelCase", BAD_IDENTIFIER_CASE),
        ("\"BadChars+\"", BAD_IDENTIFIER_CHARACTERS),
    ] {
        assert_eq!(kind(&in_category("", &format!("error {bad}"))), k, "{bad}");
    }
}

// Checks the names of a module's error, kind and category types. It
// simulates custom names, the defaults set explicitly, malformed names,
// a name that another type reserves, and two types given the same name.
#[test]
fn test_type_names() {
    log_init();

    // custom names and the defaults are accepted
    for (key, good) in [
        ("err-name", "MyError"),
        ("err-name", idents::ERROR),
        ("err-kind-name", "MyErrorKind"),
        ("err-kind-name", idents::ERROR_KIND),
        ("err-cat-name", "MyErrorCategory"),
        ("err-cat-name", idents::ERROR_CATEGORY),
    ] {
        let s = with_module_spec(&format!("{key} {good}"));
        assert!(KdlParser::parse_str(&s).is_ok(), "{key} {good}");
    }

    // each type name follows the type name rules
    for key in ["err-name", "err-kind-name", "err-cat-name"] {
        for (bad, k) in BAD_TYPE_NAMES {
            let s = with_module_spec(&format!("{key} {bad}"));
            assert_eq!(kind(&s), k, "{key} {bad}");
        }
    }

    // a type cannot take the default name of another type
    for (key, bad) in [
        ("err-name", idents::ERROR_KIND),
        ("err-name", idents::ERROR_CATEGORY),
        ("err-kind-name", idents::ERROR),
        ("err-kind-name", idents::ERROR_CATEGORY),
        ("err-cat-name", idents::ERROR),
        ("err-cat-name", idents::ERROR_KIND),
    ] {
        let s = with_module_spec(&format!("{key} {bad}"));
        assert_eq!(kind(&s), BAD_MODULE_IDENTIFIER, "{key} {bad}");
    }

    // two types cannot share a custom name
    for pair in [
        "err-name Same; err-kind-name Same",
        "err-name Same; err-cat-name Same",
        "err-kind-name Same; err-cat-name Same",
    ] {
        assert_eq!(kind(&with_module_spec(pair)), NAME_COLLISION, "{pair}");
    }
}

// Checks that `variant-type` is an unknown setting of a module, a category
// and an error. It simulates a specification written for tighterror-build
// 0.0.24, which generated variant types.
#[test]
fn test_variant_type_is_unknown() {
    log_init();

    // the setting is rejected on each node that took it
    for s in [
        with_module_spec("variant-type #true"),
        in_category("spec { variant-type #true }", "error A_ERR"),
        in_category("", "error A_ERR { spec { variant-type #true } }"),
        in_category("", "error A_ERR { spec { variant-type CustomName } }"),
    ] {
        assert_eq!(kind(&s), BAD_OBJECT_ATTRIBUTE, "{s}");
    }
}

// Checks which categories get a category type and under which name. It
// simulates a module default that one category turns off, a category that
// names its type, and a wrapping category that the default skips.
#[test]
fn test_category_type() {
    log_init();

    // a module default, a category that turns it off, a named type and a
    // wrapping category
    let s = "module errors {
 spec { category-type #true }
 category Args { error NO_VALUE }
 category General { spec { category-type #false }; error TIMEOUT }
 category Io { spec { category-type FileError }; error NO_FILE }
 category Text { spec { wrap-error-type text::Error; wrap-kind-type text::ErrorKind } }
}";
    let m = &KdlParser::parse_str(s).unwrap().modules[0];
    let types: Vec<(String, bool)> = m
        .categories
        .iter()
        .map(|c| (c.category_type_name(), m.cat_has_category_type(c)))
        .collect();
    assert_eq!(
        types,
        [
            ("ArgsError".to_owned(), true),
            ("GeneralError".to_owned(), false),
            ("FileError".to_owned(), true),
            ("TextError".to_owned(), false),
        ]
    );

    // without a default, a category gets no category type
    let s = in_category("", "error A_ERR");
    let m = &KdlParser::parse_str(&s).unwrap().modules[0];
    assert!(!m.cat_has_category_type(&m.categories[0]));

    // the module takes a bool, not a name, and an error doesn't take it
    assert_eq!(
        kind(&with_module_spec("category-type ArgsError")),
        BAD_VALUE_TYPE
    );
    let s = in_category("", "error A_ERR { spec { category-type #true } }");
    assert_eq!(kind(&s), BAD_OBJECT_ATTRIBUTE);

    // a category takes a bool or a name
    let s = in_category("spec { category-type 1 }", "error A_ERR");
    assert_eq!(kind(&s), BAD_VALUE_TYPE);
}

// Checks the names of category types and of their variants. It simulates
// malformed names, names that the module's other types take, two
// categories that want one name, and errors whose variant names clash.
#[test]
fn test_category_type_names() {
    log_init();

    // a name follows the type name rules and is not a reserved name
    for (bad, k) in BAD_TYPE_NAMES {
        let s = in_category(&format!("spec {{ category-type {bad} }}"), "error A_ERR");
        assert_eq!(kind(&s), k, "{bad}");
    }
    let s = in_category("spec { category-type ErrorKind }", "error A_ERR");
    assert_eq!(kind(&s), BAD_MODULE_IDENTIFIER);

    // a name, given or derived, cannot be the name of another type of the
    // module
    for key in ["err-name", "err-kind-name", "err-cat-name"] {
        let s = format!(
            "module errors {{\n spec {{ {key} GeneralError }}\n category General {{ spec {{ category-type #true }}; error A_ERR }}\n}}"
        );
        assert_eq!(kind(&s), NAME_COLLISION, "{key}");
    }

    // without a category type the name is free
    let s =
        "module errors {\n spec { err-name GeneralError }\n category General { error A_ERR }\n}";
    assert!(KdlParser::parse_str(s).is_ok());

    // two categories cannot have category types of the same name
    for name in ["Same", "TwoError"] {
        let s = format!(
            "module errors {{\n category One {{ spec {{ category-type {name} }}; error A_ERR }}\n category Two {{ spec {{ category-type #true }}; error B_ERR }}\n category Three {{ spec {{ category-type Same }}; error C_ERR }}\n}}"
        );
        assert_eq!(kind(&s), NON_UNIQUE_NAME, "{name}");
    }

    // two errors cannot give the same variant name
    let s = in_category("spec { category-type #true }", "error A_B1\nerror A_B_1");
    assert_eq!(kind(&s), NON_UNIQUE_NAME);
    let s = in_category("", "error A_B1\nerror A_B_1");
    assert!(KdlParser::parse_str(&s).is_ok());

    // a variant name cannot be a keyword
    let s = in_category("spec { category-type #true }", "error SELF");
    assert_eq!(kind(&s), BAD_NAME);
    let s = in_category("", "error SELF");
    assert!(KdlParser::parse_str(&s).is_ok());
}

// An error A_ERR with the given body, in a category with a category type.
fn error_with(body: &str) -> String {
    in_category(
        "spec { category-type #true }",
        &format!("error A_ERR {{\n{body}\n}}"),
    )
}

// Checks that the fields and the format of an error map to the spec model.
// It simulates the error of a command line parser that keeps the bad
// argument and its position, and shows the argument alone.
#[test]
fn test_fields_and_format() {
    log_init();

    // two fields, one with a doc, and a format that names one of them
    let s = error_with(
        "spec { format \"no such option: {arg:?}\" }
         field arg type=\"std::ffi::OsString\" { spec { doc \"The option.\" } }
         field index type=usize",
    );
    let e = &KdlParser::parse_str(&s).unwrap().modules[0].categories[0].errors[0];
    assert_eq!(e.format.as_deref(), Some("no such option: {arg:?}"));
    assert_eq!(
        e.fields,
        [
            FieldSpec {
                name: "arg".into(),
                ty: "std::ffi::OsString".into(),
                doc: Some("The option.".into()),
                lifetimes: vec![],
            },
            FieldSpec {
                name: "index".into(),
                ty: "usize".into(),
                doc: None,
                lifetimes: vec![],
            },
        ]
    );

    // fields without a format, of types that are not paths
    let s = error_with("field pair type=\"(u8, &'static str)\"\nfield bytes type=\"[u8; 4]\"");
    let e = &KdlParser::parse_str(&s).unwrap().modules[0].categories[0].errors[0];
    assert_eq!(e.format, None);
    assert_eq!(e.fields.len(), 2);

    // a module default gives the category the category type that fields need
    let s = "module errors {\n spec { category-type #true }\n category General { error A_ERR { field arg type=u8 } }\n}";
    assert!(KdlParser::parse_str(s).is_ok());
}

// Checks the mistakes in the fields and the format of an error. It
// simulates fields without a type or with a bad name, formats that name no
// field, and fields or formats in a category without a category type.
#[test]
fn test_bad_fields_and_formats() {
    log_init();

    for (body, k) in [
        // a field without a type, or with a type that is not a Rust type
        ("field arg", MISSING_ATTRIBUTE),
        ("field arg type=\"Vec<\"", BAD_NAME),
        ("field arg type=1", BAD_VALUE_TYPE),
        // a name that repeats, is not in lower_snake_case or is a keyword
        ("field arg type=u8\nfield arg type=u16", NON_UNIQUE_NAME),
        ("field Arg type=u8", BAD_IDENTIFIER_CASE),
        ("field _arg type=u8", BAD_IDENTIFIER_CASE),
        ("field type type=u8", BAD_NAME),
        ("field gen type=u8", BAD_NAME),
        // a field takes `type` on its line and `doc` in its spec alone
        ("field arg type=u8 doc=\"x\"", BAD_OBJECT_ATTRIBUTE),
        (
            "field arg type=u8 { spec { display \"x\" } }",
            BAD_OBJECT_ATTRIBUTE,
        ),
        (
            "field arg type=u8 { field b type=u8 }",
            BAD_OBJECT_ATTRIBUTE,
        ),
        // an error holds no node other than spec and field
        ("display \"x\"", BAD_OBJECT_ATTRIBUTE),
        // a format without fields
        ("spec { format \"x\" }", MISSING_ATTRIBUTE),
        // a placeholder that names no field, a positional one, an unclosed
        // brace
        ("spec { format \"{other}\" }\nfield arg type=u8", BAD_NAME),
        (
            "spec { format \"{}\" }\nfield arg type=u8",
            BAD_OBJECT_ATTRIBUTE,
        ),
        (
            "spec { format \"{arg\" }\nfield arg type=u8",
            BAD_OBJECT_ATTRIBUTE,
        ),
    ] {
        assert_eq!(kind(&error_with(body)), k, "{body}");
    }

    // without a category type, a field or a format is rejected, also when
    // the category turns the module default off
    for body in [
        "field arg type=u8",
        "spec { format \"{arg}\" }\nfield arg type=u8",
    ] {
        let s = in_category("", &format!("error A_ERR {{\n{body}\n}}"));
        assert_eq!(kind(&s), BAD_OBJECT_ATTRIBUTE, "{body}");
        let s = format!(
            "module errors {{\n spec {{ category-type #true }}\n category General {{\n spec {{ category-type #false }}\n error A_ERR {{\n{body}\n }}\n }}\n}}"
        );
        assert_eq!(kind(&s), BAD_OBJECT_ATTRIBUTE, "{body}");
    }
}

// Checks the field types that parse as Rust types but can't be the type of
// a field of the generated enum, whose lifetime parameters come from the
// fields. It simulates borrowed, unsized and inferred types, and the types
// that are fine.
#[test]
fn test_field_types() {
    log_init();

    // a field type is sized and complete, and its lifetimes are 'static or
    // a single lowercase letter
    for ty in [
        "&str",
        "&'_ str",
        "&'ab str",
        "&'A str",
        "Vec<&str>",
        "Cow<'_, str>",
        "Box<dyn std::error::Error + 'abc>",
        "_",
        "Vec<_>",
        "impl std::fmt::Display",
        "str",
        "[u8]",
        "dyn std::error::Error",
        "Self",
        "Option<Box<Self>>",
    ] {
        let s = error_with(&format!("field arg type=\"{ty}\""));
        assert_eq!(kind(&s), BAD_VALUE_TYPE, "{ty}");
    }

    // owned types, borrows with a named lifetime, and lifetimes that a
    // closure or a function pointer takes for itself
    for ty in [
        "&'a str",
        "&'static str",
        "Vec<&'z str>",
        "std::borrow::Cow<'b, str>",
        "Box<dyn std::error::Error + Send + Sync + 'a>",
        "Box<dyn Fn(&str) -> bool>",
        "fn(&str) -> usize",
        "for<'xy> fn(&'xy str)",
        "[u8; 4]",
        "(u8, &'static [u8])",
    ] {
        let s = error_with(&format!("field arg type=\"{ty}\""));
        assert!(KdlParser::parse_str(&s).is_ok(), "{ty}");
    }
}

// Checks the lifetimes that the fields give the category type: the named
// ones other than 'static, sorted and without repeats, and none that a
// function pointer or a trait bound declares for itself. It simulates two
// errors that borrow from the same input.
#[test]
fn test_field_lifetimes() {
    log_init();

    // two errors whose fields name 'b, 'a and 'static, and lifetimes that
    // a function pointer and a closure bound declare
    let s = in_category(
        "spec { category-type #true }",
        "error A_ERR {
          field one type=\"(&'b str, &'static str)\"
          field two type=\"for<'x> fn(&'x u8, &'a u8)\"
         }
         error B_ERR {
          field three type=\"Box<dyn for<'y> Fn(&'y str) + 'b>\"
         }",
    );
    let c = &KdlParser::parse_str(&s).unwrap().modules[0].categories[0];
    let fields: Vec<&[String]> = c
        .errors
        .iter()
        .flat_map(|e| &e.fields)
        .map(|f| f.lifetimes.as_slice())
        .collect();
    assert_eq!(fields, [&["b"][..], &["a"], &["b"]]);
    assert_eq!(c.lifetimes(), ["a", "b"]);
}

// Checks the numbers of errors and categories: a number on the node's line
// or in its spec, the spec one winning as for `display`, and the number
// after the previous one when unset, as Rust enum discriminants take it.
#[test]
fn test_numbers() {
    log_init();
    let s = "
module errors {
    category Parser num=2 {
        error BAD_TOKEN
        error QUEUE_FULL num=5
        error EMPTY
        error FULL num=7 {
            spec { num 3 }
        }
    }
    category Io {
        spec { num 4 }
        error NOT_FOUND
    }
    category General {
        error TIMEOUT num=2
    }
}
";
    let m = &KdlParser::parse_str(s).unwrap().modules[0];
    let set = |c: &CategorySpec| c.errors.iter().map(|e| e.number).collect::<Vec<_>>();
    let resolved = |c: &CategorySpec| c.numbered_errors().map(|(n, _)| n).collect::<Vec<_>>();

    // the set numbers landed in their fields, the spec one winning
    assert_eq!(m.categories[0].number, Some(2));
    assert_eq!(m.categories[1].number, Some(4));
    assert_eq!(m.categories[2].number, None);
    assert_eq!(set(&m.categories[0]), [None, Some(5), None, Some(3)]);

    // an unset number follows the previous one, the first error's is 1
    assert_eq!(resolved(&m.categories[0]), [1, 5, 6, 3]);
    assert_eq!(resolved(&m.categories[1]), [1]);
    assert_eq!(resolved(&m.categories[2]), [2]);
    let categories = m.numbered_categories().map(|(n, _)| n).collect::<Vec<_>>();
    assert_eq!(categories, [2, 4, 5]);

    // the first category's number is 0, and the largest numbers count
    let s = "
module errors {
    category A { error A_ERR }
    category B num=5 { error B_ERR }
    category C { error C_ERR }
}
";
    let m = &KdlParser::parse_str(s).unwrap().modules[0];
    let categories = m.numbered_categories().map(|(n, _)| n).collect::<Vec<_>>();
    assert_eq!(categories, [0, 5, 6]);
    assert_eq!(m.category_max(), 6);
    assert_eq!(m.category_slots().iter().filter(|c| c.is_none()).count(), 4);
}

// Checks the numbers that are rejected: out of range, of the wrong type,
// shared by two errors of a category or two categories of a module, set
// twice on a line, and set where no number applies.
#[test]
fn test_bad_numbers() {
    log_init();

    // an error number is from 1 to 65535, an integer
    for (errors, kind_) in [
        ("error A num=0", NUMBER_OUT_OF_RANGE),
        ("error A num=-1", NUMBER_OUT_OF_RANGE),
        ("error A num=65536", NUMBER_OUT_OF_RANGE),
        ("error A num=\"1\"", BAD_VALUE_TYPE),
        ("error A num=1.0", BAD_VALUE_TYPE),
        ("error A { spec { num 0 } }", NUMBER_OUT_OF_RANGE),
        ("error A { spec { num #true } }", BAD_VALUE_TYPE),
    ] {
        assert_eq!(kind(&in_category("", errors)), kind_, "{errors}");
    }

    // a category number is from 0 to 65535
    for category in [
        "category General num=-1 { error A }",
        "category General num=65536 { error A }",
        "category General { spec { num -1 }; error A }",
    ] {
        let s = format!("module errors {{\n {category}\n}}\n");
        assert_eq!(kind(&s), NUMBER_OUT_OF_RANGE, "{category}");
    }

    // two errors of a category take the same number, set or following
    for errors in [
        "error A num=2\nerror B num=2",
        "error A num=2\nerror B\nerror C num=3",
        "error A\nerror B num=1",
    ] {
        assert_eq!(
            kind(&in_category("", errors)),
            NON_UNIQUE_NUMBER,
            "{errors}"
        );
    }

    // an unset number after 65535 is out of range
    let errors = "error A num=65535\nerror B";
    assert_eq!(kind(&in_category("", errors)), NUMBER_OUT_OF_RANGE);

    // errors of different categories may share a number
    let s = "module errors {\n category A { error A_ERR num=2 }\n category B { error B_ERR num=2 }\n}\n";
    assert!(KdlParser::parse_str(s).is_ok());

    // two categories of a module take the same number, set or following
    for categories in [
        "category A num=1 { error A_ERR }\ncategory B num=1 { error B_ERR }",
        "category A { error A_ERR }\ncategory B num=0 { error B_ERR }",
    ] {
        let s = format!("module errors {{\n {categories}\n}}\n");
        assert_eq!(kind(&s), NON_UNIQUE_NUMBER, "{categories}");
    }

    // a number repeats on a line, or goes on a node that takes none
    assert_eq!(
        kind(&in_category("", "error A num=1 num=2")),
        BAD_OBJECT_ATTRIBUTE
    );
    let s = "module errors num=1 {\n category General { error A }\n}\n";
    assert_eq!(kind(s), BAD_OBJECT_ATTRIBUTE);
    assert_eq!(kind(&with_module_spec("num 1")), BAD_OBJECT_ATTRIBUTE);
    let s = "module errors {\n spec { category-type #true }\n category General {\n error A {\n field f type=u8 num=1\n }\n }\n}\n";
    assert_eq!(kind(s), BAD_OBJECT_ATTRIBUTE);
}

// Checks the values of the `variant-bits` module setting: an integer from 1
// to 64, the bits of the widest underlying type.
#[test]
fn test_variant_bits() {
    log_init();

    // the widest and the narrowest are accepted
    for bits in [1, 64] {
        let s = with_module_spec(&format!("variant-bits {bits}"));
        let m = &KdlParser::parse_str(&s).unwrap().modules[0];
        assert_eq!(m.variant_bits, Some(bits));
    }

    // other values and types are rejected
    for (value, kind_) in [
        ("0", NUMBER_OUT_OF_RANGE),
        ("65", NUMBER_OUT_OF_RANGE),
        ("-1", NUMBER_OUT_OF_RANGE),
        ("\"4\"", BAD_VALUE_TYPE),
        ("4.0", BAD_VALUE_TYPE),
    ] {
        let s = with_module_spec(&format!("variant-bits {value}"));
        assert_eq!(kind(&s), kind_, "variant-bits {value}");
    }

    // it is a module setting only
    let s = in_category("spec { variant-bits 4 }", "error A");
    assert_eq!(kind(&s), BAD_OBJECT_ATTRIBUTE);
}

// Checks the `explicit-layout` module setting: with it, a module sets
// `repr`, `variant-bits` and the number of every category and error. It
// simulates a complete module, and the same module with one of them removed.
#[test]
fn test_explicit_layout() {
    log_init();
    let layout = "explicit-layout #true; repr u16; variant-bits 8";
    let module = |spec: &str, categories: &str| {
        format!("module errors {{\n spec {{ {spec} }}\n {categories}\n}}\n")
    };
    let own = "category Parser num=0 { error BAD_TOKEN num=1; error FULL num=3 }";
    let wrapping = "category Text num=2 { spec { wrap-error-type t::E; wrap-kind-type t::K } }";

    // a module with every setting is accepted, holes and wrapping included
    let s = module(layout, &format!("{own}\n{wrapping}"));
    let m = &KdlParser::parse_str(&s).unwrap().modules[0];
    assert_eq!(m.explicit_layout, Some(true));

    // a number may come from the node's `spec` too
    let categories = "category Parser { spec { num 0 }; error BAD_TOKEN { spec { num 1 } } }";
    assert!(KdlParser::parse_str(&module(layout, categories)).is_ok());

    // a missing module setting is rejected
    for spec in [
        "explicit-layout #true",
        "explicit-layout #true; repr u16",
        "explicit-layout #true; variant-bits 8",
    ] {
        assert_eq!(kind(&module(spec, own)), MISSING_ATTRIBUTE, "{spec}");
    }

    // a missing number is rejected, on a category, a wrapping category, the
    // only error of a category, an error after a numbered one, and an error
    // and a category that take the number of the next one
    for categories in [
        "category Parser { error BAD_TOKEN num=1 }",
        "category Parser num=0 { error BAD_TOKEN num=1 }\ncategory Text { spec { wrap-error-type t::E; wrap-kind-type t::K } }",
        "category Parser num=0 { error BAD_TOKEN }",
        "category Parser num=0 { error BAD_TOKEN num=1; error FULL }",
        "category Parser num=0 { error BAD_TOKEN num=1; error NEW; error FULL num=2 }",
        "category Parser num=0 { error BAD_TOKEN num=1 }\ncategory New { error NEW num=1 }\ncategory Io num=1 { error NOT_FOUND num=1 }",
    ] {
        let s = module(layout, categories);
        assert_eq!(kind(&s), MISSING_ATTRIBUTE, "{categories}");
    }

    // without the setting nothing is required
    for spec in ["", "explicit-layout #false"] {
        let s = module(spec, "category Parser { error BAD_TOKEN }");
        assert!(KdlParser::parse_str(&s).is_ok(), "{spec}");
    }

    // it is a bool, and a module setting only
    let s = with_module_spec("explicit-layout 1");
    assert_eq!(kind(&s), BAD_VALUE_TYPE);
    let s = in_category("spec { explicit-layout #true }", "error A");
    assert_eq!(kind(&s), BAD_OBJECT_ATTRIBUTE);
}

// The number, the name and the text of every error of an `io-error`
// category. An error never changes its number, and a new one takes the next.
const IO_ERRORS: [(usize, &str, &str); 39] = [
    (1, "OTHER", "other error"),
    (2, "NOT_FOUND", "entity not found"),
    (3, "PERMISSION_DENIED", "permission denied"),
    (4, "CONNECTION_REFUSED", "connection refused"),
    (5, "CONNECTION_RESET", "connection reset"),
    (6, "HOST_UNREACHABLE", "host unreachable"),
    (7, "NETWORK_UNREACHABLE", "network unreachable"),
    (8, "CONNECTION_ABORTED", "connection aborted"),
    (9, "NOT_CONNECTED", "not connected"),
    (10, "ADDR_IN_USE", "address in use"),
    (11, "ADDR_NOT_AVAILABLE", "address not available"),
    (12, "NETWORK_DOWN", "network down"),
    (13, "BROKEN_PIPE", "broken pipe"),
    (14, "ALREADY_EXISTS", "entity already exists"),
    (15, "WOULD_BLOCK", "operation would block"),
    (16, "NOT_A_DIRECTORY", "not a directory"),
    (17, "IS_A_DIRECTORY", "is a directory"),
    (18, "DIRECTORY_NOT_EMPTY", "directory not empty"),
    (
        19,
        "READ_ONLY_FILESYSTEM",
        "read-only filesystem or storage medium",
    ),
    (20, "STALE_NETWORK_FILE_HANDLE", "stale network file handle"),
    (21, "INVALID_INPUT", "invalid input parameter"),
    (22, "INVALID_DATA", "invalid data"),
    (23, "TIMED_OUT", "timed out"),
    (24, "WRITE_ZERO", "write zero"),
    (25, "STORAGE_FULL", "no storage space"),
    (26, "NOT_SEEKABLE", "seek on unseekable file"),
    (27, "QUOTA_EXCEEDED", "quota exceeded"),
    (28, "FILE_TOO_LARGE", "file too large"),
    (29, "RESOURCE_BUSY", "resource busy"),
    (30, "EXECUTABLE_FILE_BUSY", "executable file busy"),
    (31, "DEADLOCK", "deadlock"),
    (32, "CROSSES_DEVICES", "cross-device link or rename"),
    (33, "TOO_MANY_LINKS", "too many links"),
    (34, "INVALID_FILENAME", "invalid filename"),
    (35, "ARGUMENT_LIST_TOO_LONG", "argument list too long"),
    (36, "INTERRUPTED", "operation interrupted"),
    (37, "UNSUPPORTED", "unsupported"),
    (38, "UNEXPECTED_EOF", "unexpected end of file"),
    (39, "OUT_OF_MEMORY", "out of memory"),
];

// Checks the errors of an `io-error` category. It pins the number of each,
// which the docs promise to never change, and its name and text.
#[test]
fn test_io_error() {
    log_init();
    let io = "category Io { spec { io-error #true } }";
    let module = |spec: &str, categories: &str| {
        format!("module errors {{\n spec {{ {spec} }}\n {categories}\n}}\n")
    };

    // the category alone in its module holds every error, documented
    let m = &KdlParser::parse_str(&module("", io)).unwrap().modules[0];
    let c = &m.categories[0];
    assert!(c.io_error());
    let errors: Vec<(usize, &str, &str)> = c
        .numbered_errors()
        .map(|(n, e)| (n, e.name.as_str(), e.display.as_deref().unwrap()))
        .collect();
    assert_eq!(errors, IO_ERRORS);
    assert!(c.errors.iter().all(|e| e.doc.is_some()));

    // `#false` leaves an ordinary category
    let s = in_category("spec { io-error #false }", "error A_ERR");
    let c = &KdlParser::parse_str(&s).unwrap().modules[0].categories[0];
    assert!(!c.io_error());
    assert_eq!(c.errors.len(), 1);

    // the category types of the module skip the category
    let s = module("category-type #true", io);
    let m = &KdlParser::parse_str(&s).unwrap().modules[0];
    assert!(!m.cat_has_category_type(&m.categories[0]));

    // with `explicit-layout` the category sets its number, and its errors
    // have theirs
    let layout = "explicit-layout #true; repr u16; variant-bits 8";
    assert_eq!(kind(&module(layout, io)), MISSING_ATTRIBUTE);
    let numbered = "category Io num=1 { spec { io-error #true } }";
    assert!(KdlParser::parse_str(&module(layout, numbered)).is_ok());
}

// Checks what an `io-error` category rejects: errors of its own, settings
// that don't apply to it, a second one in its module, `no-std`, and an error
// name that the module already has.
#[test]
fn test_bad_io_error() {
    log_init();

    // errors, defaults for errors, and wrapping are rejected
    let s = in_category("spec { io-error #true }", "error A_ERR");
    assert_eq!(kind(&s), BAD_OBJECT_ATTRIBUTE);
    for setting in [
        "doc-from-display #true",
        "category-type #true",
        "category-type #false",
        "wrap-error-type text::Error; wrap-kind-type text::ErrorKind",
    ] {
        let s = in_category(&format!("spec {{ io-error #true; {setting} }}"), "");
        assert_eq!(kind(&s), BAD_OBJECT_ATTRIBUTE, "{setting}");
    }

    // a second category in the module is rejected, one per module is not
    let io = |name: &str| format!("category {name} {{ spec {{ io-error #true }} }}");
    let s = format!("module errors {{\n {}\n {}\n}}\n", io("Io"), io("File"));
    assert_eq!(kind(&s), BAD_OBJECT_ATTRIBUTE);
    let s = format!("module a {{ {} }}\nmodule b {{ {} }}\n", io("Io"), io("Io"));
    assert!(KdlParser::parse_str(&s).is_ok());

    // `std::io` needs `std`
    let s = format!(
        "spec {{ no-std #true }}\nmodule errors {{ {} }}\n",
        io("Io")
    );
    assert_eq!(kind(&s), BAD_OBJECT_ATTRIBUTE);

    // a name that another category has is rejected, unless every category
    // has a namespace of its own
    let categories = format!("category General {{ error NOT_FOUND }}\n {}", io("Io"));
    let s = format!("module errors {{ {categories} }}\n");
    assert_eq!(kind(&s), NON_UNIQUE_NAME);
    let s = format!("module errors {{\n spec {{ flat-kinds #false }}\n {categories}\n}}\n");
    assert!(KdlParser::parse_str(&s).is_ok());

    // it is a bool, and a category setting only
    let s = in_category("spec { io-error 1 }", "");
    assert_eq!(kind(&s), BAD_VALUE_TYPE);
    assert_eq!(
        kind(&with_module_spec("io-error #true")),
        BAD_OBJECT_ATTRIBUTE
    );
}

// Checks the `deprecated` setting of errors and categories: a note and an
// optional version, where the setting of an error wins over its category's.
// It simulates a category whose errors move elsewhere, but one of them has a
// replacement of its own.
#[test]
fn test_deprecated() {
    log_init();

    let deprecated = |note: &str, since: Option<&str>| Deprecated {
        note: note.into(),
        since: since.map(Into::into),
    };

    // the setting of an error, unset, as a note alone and with a version
    for (setting, expected) in [
        ("", None),
        (
            "deprecated \"use B_ERR instead\"",
            Some(deprecated("use B_ERR instead", None)),
        ),
        (
            "deprecated \"use B_ERR instead\" since=\"1.2.0\"",
            Some(deprecated("use B_ERR instead", Some("1.2.0"))),
        ),
        (
            "deprecated since=\"1.2.0\" \"use B_ERR instead\"",
            Some(deprecated("use B_ERR instead", Some("1.2.0"))),
        ),
    ] {
        let s = in_category("", &format!("error A_ERR {{ spec {{ {setting} }} }}"));
        let e = ErrorSpec {
            deprecated: expected,
            ..error("A_ERR")
        };
        assert_eq!(
            KdlParser::parse_str(&s).unwrap(),
            spec(vec![module("errors", vec![category("General", vec![e])])]),
            "{setting}"
        );
    }

    // the setting of a category applies to the errors that don't set it, and
    // the version of a category isn't added to the note of an error
    let s = in_category(
        "spec { deprecated \"use Io instead\" since=\"1.2.0\" }",
        "error A_ERR
        error B_ERR { spec { deprecated \"use A_ERR instead\" } }",
    );
    let s = KdlParser::parse_str(&s).unwrap();
    let c = &s.modules[0].categories[0];
    let errors: Vec<_> = c.errors.iter().map(|e| c.error_deprecated(e)).collect();
    assert_eq!(
        errors,
        [
            Some(&deprecated("use Io instead", Some("1.2.0"))),
            Some(&deprecated("use A_ERR instead", None)),
        ]
    );

    // a category that wraps another error, and one of I/O errors, take it too
    for source in [
        "wrap-error-type a::Error; wrap-kind-type a::ErrorKind",
        "io-error #true",
    ] {
        let s = with_wrapping_category(&format!("spec {{ deprecated \"old\"; {source} }}"), "");
        let s = KdlParser::parse_str(&s).unwrap();
        let c = s.modules[0].categories.iter().find(|c| c.name == "Text");
        assert!(c.unwrap().is_deprecated(), "{source}");
    }

    // on the line of an error, and in the `spec` of a module
    let s = in_category("", "error A_ERR deprecated=\"old\"");
    assert_eq!(kind(&s), BAD_OBJECT_ATTRIBUTE);
    let s = with_module_spec("deprecated \"old\"");
    assert_eq!(kind(&s), BAD_OBJECT_ATTRIBUTE);
}

// Checks that `deprecated` rejects a value that isn't a note and a `since`
// that isn't a semantic version, in an error and in a category. It simulates
// a crate that deprecates an error without saying what to use instead, and
// one that writes its version in short.
#[test]
fn test_bad_deprecated() {
    log_init();

    let kinds = |setting: &str| {
        let error = format!("error A_ERR {{ spec {{ {setting} }} }}");
        let category = format!("spec {{ {setting} }}");
        [
            kind(&in_category("", &error)),
            kind(&in_category(&category, "error A_ERR")),
        ]
    };

    // no note, or a note of another type
    for bad in [
        "deprecated",
        "deprecated #true",
        "deprecated #false",
        "deprecated #null",
        "deprecated 1",
        "deprecated since=\"1.2.0\"",
        "deprecated #true since=\"1.2.0\"",
        "deprecated \"old\" \"older\"",
        "deprecated \"old\" sinse=\"1.2.0\"",
        "deprecated \"old\" since=1.2",
    ] {
        assert_eq!(kinds(bad), [BAD_VALUE_TYPE; 2], "{bad}");
    }

    // an empty note, and a repeated version
    for bad in [
        "deprecated \"\"",
        "deprecated \" \"",
        "deprecated \"old\" since=\"1.2.0\" since=\"1.3.0\"",
    ] {
        assert_eq!(kinds(bad), [BAD_OBJECT_ATTRIBUTE; 2], "{bad}");
    }

    // versions, valid and not
    for since in ["0.1.0", "10.20.30", "1.0.0-rc.1", "1.0.0-0a+b.01"] {
        let s = format!("deprecated \"old\" since=\"{since}\"");
        let s = in_category(&format!("spec {{ {s} }}"), "error A_ERR");
        assert!(KdlParser::parse_str(&s).is_ok(), "{since}");
    }
    for since in [
        "", "1", "1.2", "v1.2.0", "1.2.0.0", "01.2.0", "1.2.0-", "1.2.0-01", "1.2.0+", " 1.2.0",
        "1.2.0\\n", "TBD",
    ] {
        let bad = format!("deprecated \"old\" since=\"{since}\"");
        assert_eq!(kinds(&bad), [BAD_OBJECT_ATTRIBUTE; 2], "{since:?}");
    }

    // a version belongs to `deprecated` only
    let s = in_category("spec { doc \"Old.\" since=\"1.2.0\" }", "error A_ERR");
    assert_eq!(kind(&s), BAD_VALUE_TYPE);
}
