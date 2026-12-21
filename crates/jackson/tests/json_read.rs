//! JSON parsing and writing compared with Jackson 2.22.1 (fixtures recorded by reference/jackson/JsonCases.java).

use jackson::convert::node_to_json_string;
use jackson::json::{ReadFeatures, read_tree};
use jackson::node::JsonNode;

fn node_class(n: &JsonNode) -> &'static str {
    match n {
        JsonNode::Object(_) => "ObjectNode",
        JsonNode::Array(_) => "ArrayNode",
        JsonNode::Text(_) => "TextNode",
        JsonNode::Binary(_) => "BinaryNode",
        JsonNode::Boolean(_) => "BooleanNode",
        JsonNode::Null => "NullNode",
        JsonNode::Missing => "MissingNode",
        JsonNode::Short(_) => "ShortNode",
        JsonNode::Int(_) => "IntNode",
        JsonNode::Long(_) => "LongNode",
        JsonNode::BigInteger(_) => "BigIntegerNode",
        JsonNode::Float(_) => "FloatNode",
        JsonNode::Double(_) => "DoubleNode",
        JsonNode::Decimal(_) => "DecimalNode",
        JsonNode::Pojo(_) => "POJONode",
    }
}

fn unquote(line: &str) -> String {
    read_tree(line, ReadFeatures::default()).unwrap().text_value().unwrap().to_string()
}

#[test]
fn matches_jackson_on_recorded_cases() {
    let cases = include_str!("fixtures/json-cases.txt");
    let expected = include_str!("fixtures/json-expected.txt");
    let mut failures = Vec::new();
    for (c, e) in cases.lines().zip(expected.lines()) {
        let input = unquote(c);
        let want = unquote(e);
        let got = match read_tree(&input, ReadFeatures { strict_duplicate_detection: true, ..Default::default() }) {
            Ok(n) => format!("OK {} {} PRETTY {}", node_class(&n), n.to_java_string(), node_to_json_string(&n, true, true)),
            Err(e) => format!("ERR {}: {}", e.class, e.message),
        };
        if got != want {
            failures.push(format!("input {c}\n  want {want:?}\n  got  {got:?}"));
        }
    }
    assert!(failures.is_empty(), "{} mismatches:\n{}", failures.len(), failures.join("\n"));
}

/// The parser features MockServer's `ObjectMapperFactory` turns on (comments, trailing commas, missing values, leading
/// zeros, …), recorded by reference/jackson/MockServerJsonCases.java.
#[test]
fn matches_jackson_with_mockserver_features() {
    let cases = include_str!("fixtures/mockserver-json-cases.txt");
    let expected = include_str!("fixtures/mockserver-json-expected.txt");
    let mut failures = Vec::new();
    for (c, e) in cases.lines().zip(expected.lines()) {
        let input = unquote(c);
        let want = unquote(e);
        let got = match read_tree(&input, ReadFeatures::mockserver()) {
            Ok(n) => format!("OK {} {}", node_class(&n), n.to_java_string()),
            Err(e) => format!("ERR {}: {}", e.class, e.message),
        };
        if got != want {
            failures.push(format!("input {c}\n  want {want:?}\n  got  {got:?}"));
        }
    }
    assert!(failures.is_empty(), "{} mismatches:\n{}", failures.len(), failures.join("\n"));
}

fn hex(line: &str) -> Vec<u8> {
    (0..line.len()).step_by(2).map(|i| u8::from_str_radix(&line[i..i + 2], 16).unwrap()).collect()
}

/// `new ObjectMapper().readTree(byte[])` on raw bytes (UTF-8 valid and not, BOMs, UTF-16, UTF-32), recorded by
/// reference/jackson/JsonBytesCases.java in the 9.1.0 webhook image's JVM (Jackson 2.22.3).
#[test]
fn matches_jackson_reading_bytes() {
    let cases = include_str!("fixtures/json-bytes-cases.txt");
    let expected = include_str!("fixtures/json-bytes-expected.txt");
    let mut failures = Vec::new();
    for (c, e) in cases.lines().zip(expected.lines()) {
        let want = unquote(e);
        let got = match jackson::json::read_tree_bytes(&hex(c.trim()), ReadFeatures { tree_member_values: true, ..Default::default() }) {
            Ok(n) => format!("OK {} {}", node_class(&n), n.to_java_string()),
            Err(e) => format!("ERR {}: {}", e.class, e.message),
        };
        if got != want {
            failures.push(format!("input {c}\n  want {want:?}\n  got  {got:?}"));
        }
    }
    assert!(failures.is_empty(), "{} mismatches:\n{}", failures.len(), failures.join("\n"));
}

/// jackson-core 2.23's error text on the vectors of mock-server's `tests/files/jackson-syntax` (a48, b15, d01-d03):
/// a raw line break inside a string value counts as a line, and an escaped name's surrogates are paired or rejected.
fn mockserver_error(text: &str) -> String {
    let e = read_tree(text, ReadFeatures::mockserver()).unwrap_err();
    format!("{}: {}", e.class, e.message)
}

const SRC: &str = "[Source: REDACTED (`StreamReadFeature.INCLUDE_SOURCE_IN_LOCATION` disabled);";

#[test]
fn a_line_break_in_a_string_value_moves_the_line_a48_b15() {
    assert_eq!(
        mockserver_error("{\"a\": \"x\ny\""),
        format!(
            "com.fasterxml.jackson.core.io.JsonEOFException: Unexpected end-of-input: expected close marker for Object (start marker at {SRC} line: 1, column: 1])\n at {SRC} line: 2, column: 3]"
        )
    );
    assert_eq!(
        mockserver_error("{\"a\": \"x\ny"),
        format!("com.fasterxml.jackson.core.io.JsonEOFException: Unexpected end-of-input: was expecting closing quote for a string value\n at {SRC} line: 2, column: 2]")
    );
}

#[test]
fn cr_and_crlf_in_a_string_value_count_once_and_a_name_counts_none() {
    let eof = |line: u32, col: u32| {
        format!("com.fasterxml.jackson.core.io.JsonEOFException: Unexpected end-of-input: was expecting closing quote for a string value\n at {SRC} line: {line}, column: {col}]")
    };
    assert_eq!(mockserver_error("{\"a\": \"x\ry"), eof(2, 2));
    assert_eq!(mockserver_error("{\"a\": \"x\r\ny"), eof(2, 2));
    assert_eq!(mockserver_error("{\"a\": \"x\n\ny"), eof(3, 2));
    assert_eq!(mockserver_error("{\"a\": 'x\ny"), eof(2, 2));
    // a raw line break inside a name moves nothing
    let e = mockserver_error("{\"a\nb");
    assert!(e.ends_with("line: 1, column: 6]"), "{e}");
}

#[test]
fn a_broken_surrogate_pair_in_an_escaped_name_fails_d01_d02_d03() {
    let parse = |detail: &str, col: u32| format!("com.fasterxml.jackson.core.JsonParseException: {detail}\n at {SRC} line: 1, column: {col}]");
    assert_eq!(
        mockserver_error(r#"{"\ud800x": 1}"#),
        parse("Broken surrogate pair in field name: expected '\\' to start low surrogate, got 0x78", 9)
    );
    assert_eq!(mockserver_error(r#"{"\udc00": 1}"#), parse("Unexpected low surrogate in field name: 0xdc00", 9));
    assert_eq!(
        mockserver_error(r#"{"\ud800\u0041": 1}"#),
        parse("Broken surrogate pair in field name: expected low surrogate, got 0x0041", 15)
    );
    // a well-formed pair, and a surrogate escape in a value, still read
    assert!(read_tree(r#"{"\ud83d\ude00": "\ud800"}"#, ReadFeatures::mockserver()).is_ok());
}
