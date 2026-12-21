use super::*;

fn parse(src: &[u8]) -> Result<Object, ParseError> {
    Lexer::new(src, 0).parse_object()
}

fn string(src: &[u8]) -> Vec<u8> {
    match parse(src) {
        Ok(Object::String(s)) => s,
        other => panic!("not a string: {other:?}"),
    }
}

#[test]
fn parses_scalars() {
    assert_eq!(parse(b"  42 "), Ok(Object::Int(42)));
    assert_eq!(parse(b"-3.5"), Ok(Object::Real(-3.5)));
    assert_eq!(parse(b".5"), Ok(Object::Real(0.5)));
    assert_eq!(parse(b"true"), Ok(Object::Bool(true)));
    assert_eq!(parse(b"null"), Ok(Object::Null));
    assert_eq!(parse(b"/A#20B"), Ok(Object::Name(b"A B".to_vec())));
    assert_eq!(parse(b"12 0 R"), Ok(Object::Ref(12, 0)));
    assert_eq!(parse(b"% comment\n7"), Ok(Object::Int(7)));
    assert_eq!(parse(b"99999999999999999999"), Ok(Object::Real(1e20)));
}

#[test]
fn parses_literal_string_escapes() {
    assert_eq!(string(b"(a\\(b\\)c)"), b"a(b)c");
    assert_eq!(string(b"(nested (parens) ok)"), b"nested (parens) ok");
    assert_eq!(string(b"(\\351\\0\\101x)"), [0xE9, 0, b'A', b'x']);
    assert_eq!(string(b"(\\n\\t\\\\)"), b"\n\t\\");
    assert_eq!(string(b"(line\\\ncontinued)"), b"linecontinued");
    assert_eq!(string(b"(cr\r\nlf)"), b"cr\nlf");
    assert_eq!(string(b"(\\q)"), b"q");
}

#[test]
fn parses_hex_strings() {
    assert_eq!(string(b"<FEFF 0041>"), [0xFE, 0xFF, 0x00, 0x41]);
    assert_eq!(string(b"<414>"), [0x41, 0x40]);
    assert_eq!(string(b"<>"), b"");
}

#[test]
fn parses_arrays_and_dictionaries() {
    let object = parse(b"<< /Kids [1 0 R 2 0 R] /Count 2 /N [1 2 3] /D <</X (y)>> >>").unwrap();
    let dict = object.as_dict().unwrap();
    assert_eq!(
        dict.get(b"Kids"),
        Some(&Object::Array(vec![Object::Ref(1, 0), Object::Ref(2, 0)]))
    );
    assert_eq!(dict.get(b"Count"), Some(&Object::Int(2)));
    assert_eq!(
        dict.get(b"N"),
        Some(&Object::Array(vec![
            Object::Int(1),
            Object::Int(2),
            Object::Int(3)
        ]))
    );
    let inner = dict.get(b"D").unwrap().as_dict().unwrap();
    assert_eq!(inner.get(b"X"), Some(&Object::String(b"y".to_vec())));
}

#[test]
fn rejects_malformed_objects() {
    assert_eq!(parse(b"(unterminated"), Err(ParseError));
    assert_eq!(parse(b"<4142"), Err(ParseError));
    assert_eq!(parse(b"[1 2"), Err(ParseError));
    assert_eq!(parse(b"<< /A 1"), Err(ParseError));
    assert_eq!(parse(b"endobj"), Err(ParseError));
    assert_eq!(parse(b""), Err(ParseError));
    assert_eq!(parse(b"]"), Err(ParseError));
    let deep = "[".repeat(10_000);
    assert_eq!(parse(deep.as_bytes()), Err(ParseError));
}
