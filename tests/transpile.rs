use perejil::transpile;

#[test]
fn test_transpile_returns_mermaid_code() {
    let source = include_str!("fixtures/sofrito.perejil");
    let expected = include_str!("fixtures/sofrito.mermaid");

    let output = transpile(source).unwrap();

    assert_eq!(output, expected);
}

#[test]
fn test_transpile_handles_steps_terminated_with_eof() {
    let source = include_str!("fixtures/eof.perejil");
    let expected = include_str!("fixtures/eof.mermaid");

    let output = transpile(source).unwrap();

    assert_eq!(output, expected);
}

#[test]
fn test_transpile_handles_eof_with_no_steps() {
    let source = include_str!("fixtures/eof_no_steps.perejil");
    let expected = include_str!("fixtures/eof_no_steps.mermaid");

    let output = transpile(source).unwrap();

    assert_eq!(output, expected);
}
