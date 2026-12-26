#![cfg(feature = "serde")]

use ego_tree::Tree;
use ego_tree::tree;
use serde_test::{Token, assert_de_tokens, assert_de_tokens_error, assert_tokens};

#[test]
fn test_internal_serde_repr_trivial() {
    let tree = tree!("a");

    assert_tokens(
        &tree,
        &[
            Token::Struct {
                name: "Node",
                len: 2,
            },
            Token::BorrowedStr("value"),
            Token::BorrowedStr("a"),
            Token::BorrowedStr("children"),
            Token::Seq { len: Some(0) },
            Token::SeqEnd,
            Token::StructEnd,
        ],
    );
}

#[test]
fn test_internal_serde_repr() {
    let tree = tree!("a" => {"b", "c" => {"d", "e"}, "f"});

    assert_tokens(
        &tree,
        &[
            Token::Struct {
                name: "Node",
                len: 2,
            },
            Token::BorrowedStr("value"),
            Token::BorrowedStr("a"),
            Token::BorrowedStr("children"),
            Token::Seq { len: Some(3) },
            Token::Struct {
                name: "Node",
                len: 2,
            },
            Token::BorrowedStr("value"),
            Token::BorrowedStr("b"),
            Token::BorrowedStr("children"),
            Token::Seq { len: Some(0) },
            Token::SeqEnd,
            Token::StructEnd,
            Token::Struct {
                name: "Node",
                len: 2,
            },
            Token::BorrowedStr("value"),
            Token::BorrowedStr("c"),
            Token::BorrowedStr("children"),
            Token::Seq { len: Some(2) },
            Token::Struct {
                name: "Node",
                len: 2,
            },
            Token::BorrowedStr("value"),
            Token::BorrowedStr("d"),
            Token::BorrowedStr("children"),
            Token::Seq { len: Some(0) },
            Token::SeqEnd,
            Token::StructEnd,
            Token::Struct {
                name: "Node",
                len: 2,
            },
            Token::BorrowedStr("value"),
            Token::BorrowedStr("e"),
            Token::BorrowedStr("children"),
            Token::Seq { len: Some(0) },
            Token::SeqEnd,
            Token::StructEnd,
            Token::SeqEnd,
            Token::StructEnd,
            Token::Struct {
                name: "Node",
                len: 2,
            },
            Token::BorrowedStr("value"),
            Token::BorrowedStr("f"),
            Token::BorrowedStr("children"),
            Token::Seq { len: Some(0) },
            Token::SeqEnd,
            Token::StructEnd,
            Token::SeqEnd,
            Token::StructEnd,
        ],
    );
}

#[test]
fn test_deserialize_keys_that_are_not_borrowed() {
    let tree = tree!(1);

    for (value, children) in [
        (Token::Str("value"), Token::Str("children")),
        (Token::String("value"), Token::String("children")),
        (Token::Bytes(b"value"), Token::Bytes(b"children")),
    ] {
        assert_de_tokens(
            &tree,
            &[
                Token::Map { len: None },
                value,
                Token::I32(1),
                children,
                Token::Seq { len: Some(0) },
                Token::SeqEnd,
                Token::MapEnd,
            ],
        );
    }
}

#[test]
fn test_deserialize_unknown_field() {
    assert_de_tokens_error::<Tree<i32>>(
        &[Token::Map { len: None }, Token::Str("parent")],
        "unknown field `parent`, expected `value` or `children`",
    );
}
