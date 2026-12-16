use perejil::transpile;

#[test]
fn test_transpile_returns_mermaid_code() {
    let source = include_str!("fixtures/sofrito.perejil");
    let expected = include_str!("fixtures/sofrito.mermaid");

    let output = transpile(source).unwrap();

    // the fixture file ends with a newline, but the output doesn't
    assert_eq!(output, expected.trim_end());
}
