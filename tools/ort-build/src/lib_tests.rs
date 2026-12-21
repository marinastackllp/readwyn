use super::*;

/// A length-delimited field.
fn bytes(number: u64, data: &[u8]) -> Vec<u8> {
    let mut out = vec![(number << 3 | 2) as u8, data.len() as u8];
    out.extend_from_slice(data);
    out
}

fn node(op: &str, domain: &str, extra: &[u8]) -> Vec<u8> {
    let mut n = bytes(4, op.as_bytes());
    if !domain.is_empty() {
        n.extend(bytes(7, domain.as_bytes()));
    }
    n.extend_from_slice(extra);
    n
}

fn opset(domain: &str, version: u8) -> Vec<u8> {
    let mut o = bytes(1, domain.as_bytes());
    o.extend([2 << 3, version]);
    o
}

#[test]
fn the_config_lists_the_operators_of_each_domain_with_its_opset_and_the_subgraphs() {
    // A Loop whose body has an Add; a contrib operator.
    let body = bytes(1, &node("Add", "", &[]));
    let attribute = bytes(6, &body);
    let mut graph = bytes(1, &node("Loop", "", &bytes(5, &attribute)));
    graph.extend(bytes(1, &node("MatMul", "", &[])));
    graph.extend(bytes(
        1,
        &node("DynamicQuantizeMatMul", "com.microsoft", &[]),
    ));
    let mut model = bytes(7, &graph);
    model.extend(bytes(8, &opset("", 17)));
    model.extend(bytes(8, &opset("com.microsoft", 1)));
    let config = ops_config(&[model]).expect("config");
    assert_eq!(
        config.lines().skip(1).collect::<Vec<_>>(),
        vec![
            "ai.onnx;17;Add,Loop,MatMul",
            "com.microsoft;1;DynamicQuantizeMatMul"
        ]
    );
}

#[test]
fn a_broken_model_is_an_error() {
    assert!(model_ops(&[0x3a, 0x7f]).is_err());
    let graph = bytes(1, &node("Gelu", "com.microsoft", &[]));
    let model = bytes(7, &graph);
    let error = ops_config(&[model]).unwrap_err();
    assert!(error.contains("com.microsoft"), "{error}");
}

fn varint_field(number: u64, value: u8) -> Vec<u8> {
    vec![(number << 3) as u8, value]
}

/// A ValueInfoProto of a tensor of the ONNX element type `elem`.
fn tensor_value(elem: u8) -> Vec<u8> {
    let tensor = varint_field(1, elem);
    bytes(2, &bytes(1, &tensor))
}

#[test]
fn the_config_allows_only_the_types_of_the_models() {
    // A float initializer, an int64 value, a Cast to bool, and a subgraph with uint8.
    let mut graph = bytes(5, &varint_field(2, 1));
    graph.extend(bytes(13, &tensor_value(7)));
    let to = {
        let mut a = bytes(1, b"to");
        a.extend(varint_field(3, 9));
        a
    };
    graph.extend(bytes(1, &node("Cast", "", &bytes(5, &to))));
    let body = bytes(11, &tensor_value(2));
    let branch = bytes(6, &body);
    graph.extend(bytes(1, &node("If", "", &bytes(5, &branch))));
    let mut model = bytes(7, &graph);
    model.extend(bytes(8, &opset("", 17)));
    let config = ops_config(&[model]).expect("config");
    assert_eq!(
        config.lines().skip(1).collect::<Vec<_>>(),
        vec![
            "!globally_allowed_types;bool,float,int64_t,uint8_t",
            "ai.onnx;17;Cast,If",
        ]
    );
}

#[test]
fn a_type_that_onnx_runtime_cannot_reduce_is_an_error() {
    // complex64
    let graph = bytes(13, &tensor_value(14));
    let mut model = bytes(7, &graph);
    model.extend(bytes(8, &opset("", 17)));
    let error = ops_config(&[model]).unwrap_err();
    assert!(error.contains("14"), "{error}");
}

#[test]
fn the_build_folder_names_the_list_and_the_options() {
    let a = build_folder(b"ai.onnx;17;Add\n", &["--disable_rtti"]);
    assert!(a.starts_with(&format!("build-{VERSION}-")), "{a}");
    assert_ne!(
        a,
        build_folder(b"ai.onnx;17;Add,Mul\n", &["--disable_rtti"])
    );
    assert_ne!(a, build_folder(b"ai.onnx;17;Add\n", &[]));
    assert_eq!(a, build_folder(b"ai.onnx;17;Add\n", &["--disable_rtti"]));
}

#[test]
fn the_build_reduces_the_types_and_keeps_the_speed_options() {
    assert!(BUILD_OPTIONS.contains(&"--enable_reduced_operator_type_support"));
    for slow in ["MinSizeRel", "-Os", "-Oz"] {
        assert!(
            !BUILD_OPTIONS.iter().any(|o| o.contains(slow)),
            "{slow} costs speed"
        );
    }
}

#[test]
fn a_new_build_takes_the_sources_of_the_dependencies_of_an_earlier_one() {
    let dir = tempfile::tempdir().unwrap();
    let deps = dir.path().join("_deps");
    for name in [
        "abseil_cpp-src",
        "abseil_cpp-build",
        "onnx-src",
        "onnx-subbuild",
    ] {
        std::fs::create_dir_all(deps.join(name)).unwrap();
    }
    std::fs::write(deps.join("notes-src"), "").unwrap();
    assert_eq!(
        dependency_sources(&deps),
        vec![
            format!(
                "FETCHCONTENT_SOURCE_DIR_ABSEIL_CPP={}",
                deps.join("abseil_cpp-src").display()
            ),
            format!(
                "FETCHCONTENT_SOURCE_DIR_ONNX={}",
                deps.join("onnx-src").display()
            ),
        ]
    );
    assert!(dependency_sources(&dir.path().join("missing")).is_empty());
}
