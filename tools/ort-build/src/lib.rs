//! The build of ONNX Runtime with only the operators of the voices: the operators of the models,
//! read from their protobuf, as the configuration of a reduced build.

use std::collections::{BTreeMap, BTreeSet};

/// The version that `ort` 2.0.0-rc.15 links.
pub const VERSION: &str = "1.31.0";

pub const SOURCE_URL: &str =
    "https://github.com/microsoft/onnxruntime/archive/refs/tags/v1.31.0.tar.gz";

enum Field<'a> {
    Varint(u64),
    Bytes(&'a [u8]),
    Other,
}

fn varint(data: &[u8], at: &mut usize) -> Result<u64, String> {
    let mut value = 0u64;
    for shift in (0..64).step_by(7) {
        let byte = *data.get(*at).ok_or("a varint past the end")?;
        *at += 1;
        value |= u64::from(byte & 0x7f) << shift;
        if byte & 0x80 == 0 {
            return Ok(value);
        }
    }
    Err("a varint of more than 10 bytes".to_owned())
}

fn fields(data: &[u8]) -> Result<Vec<(u64, Field<'_>)>, String> {
    let mut out = Vec::new();
    let mut at = 0;
    while at < data.len() {
        let key = varint(data, &mut at)?;
        let (number, kind) = (key >> 3, key & 7);
        let field = match kind {
            0 => Field::Varint(varint(data, &mut at)?),
            1 => {
                at += 8;
                Field::Other
            }
            2 => {
                let len = usize::try_from(varint(data, &mut at)?).map_err(|e| e.to_string())?;
                let end = at.checked_add(len).ok_or("a length past the end")?;
                let bytes = data.get(at..end).ok_or("a length past the end")?;
                at = end;
                Field::Bytes(bytes)
            }
            5 => {
                at += 4;
                Field::Other
            }
            other => return Err(format!("the wire type {other}")),
        };
        out.push((number, field));
    }
    if at > data.len() {
        return Err("a field past the end".to_owned());
    }
    Ok(out)
}

fn text(bytes: &[u8]) -> Result<String, String> {
    String::from_utf8(bytes.to_vec()).map_err(|e| e.to_string())
}

fn graph_ops(graph: &[u8], out: &mut BTreeSet<(String, String)>) -> Result<(), String> {
    for (number, field) in fields(graph)? {
        let (1, Field::Bytes(node)) = (number, field) else {
            continue;
        };
        let (mut op, mut domain) = (String::new(), String::new());
        for (number, field) in fields(node)? {
            match (number, field) {
                (4, Field::Bytes(b)) => op = text(b)?,
                (7, Field::Bytes(b)) => domain = text(b)?,
                (5, Field::Bytes(attribute)) => {
                    for (number, field) in fields(attribute)? {
                        if let (6 | 11, Field::Bytes(sub)) = (number, field) {
                            graph_ops(sub, out)?;
                        }
                    }
                }
                _ => {}
            }
        }
        out.insert((domain, op));
    }
    Ok(())
}

fn type_name(elem: u64) -> Result<Option<&'static str>, String> {
    Ok(Some(match elem {
        0 => return Ok(None),
        1 => "float",
        2 => "uint8_t",
        3 => "int8_t",
        4 => "uint16_t",
        5 => "int16_t",
        6 => "int32_t",
        7 => "int64_t",
        8 => "std::string",
        9 => "bool",
        10 => "MLFloat16",
        11 => "double",
        12 => "uint32_t",
        13 => "uint64_t",
        16 => "BFloat16",
        17 => "Float8E4M3FN",
        18 => "Float8E4M3FNUZ",
        19 => "Float8E5M2",
        20 => "Float8E5M2FNUZ",
        other => return Err(format!("the element type {other} has no reduced build")),
    }))
}

fn add_type(elem: u64, out: &mut BTreeSet<&'static str>) -> Result<(), String> {
    if let Some(name) = type_name(elem)? {
        out.insert(name);
    }
    Ok(())
}

/// TypeProto: 1 tensor, 4 sequence, 5 map, 8 sparse tensor, 9 optional.
fn type_proto_types(proto: &[u8], out: &mut BTreeSet<&'static str>) -> Result<(), String> {
    for (number, field) in fields(proto)? {
        let (1 | 4 | 5 | 8 | 9, Field::Bytes(inner)) = (number, field) else {
            continue;
        };
        for (inner_number, inner_field) in fields(inner)? {
            match (number, inner_number, inner_field) {
                (1 | 8 | 5, 1, Field::Varint(elem)) => add_type(elem, out)?,
                (4 | 9, 1, Field::Bytes(sub)) | (5, 2, Field::Bytes(sub)) => {
                    type_proto_types(sub, out)?;
                }
                _ => {}
            }
        }
    }
    Ok(())
}

fn tensor_types(
    tensor: &[u8],
    sparse: bool,
    out: &mut BTreeSet<&'static str>,
) -> Result<(), String> {
    for (number, field) in fields(tensor)? {
        match (sparse, number, field) {
            (false, 2, Field::Varint(elem)) => add_type(elem, out)?,
            (true, 1 | 2, Field::Bytes(inner)) => tensor_types(inner, false, out)?,
            _ => {}
        }
    }
    Ok(())
}

fn graph_types(graph: &[u8], out: &mut BTreeSet<&'static str>) -> Result<(), String> {
    // GraphProto: 1 node, 5 initializer, 11 input, 12 output, 13 value_info, 15 sparse_initializer.
    for (number, field) in fields(graph)? {
        match (number, field) {
            (5, Field::Bytes(tensor)) => tensor_types(tensor, false, out)?,
            (15, Field::Bytes(tensor)) => tensor_types(tensor, true, out)?,
            (11..=13, Field::Bytes(value)) => {
                for (number, field) in fields(value)? {
                    if let (2, Field::Bytes(proto)) = (number, field) {
                        type_proto_types(proto, out)?;
                    }
                }
            }
            (1, Field::Bytes(node)) => {
                for (number, field) in fields(node)? {
                    if let (5, Field::Bytes(attribute)) = (number, field) {
                        attribute_types(attribute, out)?;
                    }
                }
            }
            _ => {}
        }
    }
    Ok(())
}

/// AttributeProto: 1 name, 3 i, 5 t, 6 g, 10 tensors, 11 graphs, 14 tp, 15 type_protos, 22
/// sparse_tensor, 23 sparse_tensors.
fn attribute_types(attribute: &[u8], out: &mut BTreeSet<&'static str>) -> Result<(), String> {
    let fields = fields(attribute)?;
    let names_a_type = fields
        .iter()
        .any(|(number, field)| matches!((number, field), (1, Field::Bytes(b"to" | b"dtype"))));
    for (number, field) in fields {
        match (number, field) {
            (3, Field::Varint(elem)) if names_a_type => add_type(elem, out)?,
            (5 | 10, Field::Bytes(tensor)) => tensor_types(tensor, false, out)?,
            (22 | 23, Field::Bytes(tensor)) => tensor_types(tensor, true, out)?,
            (6 | 11, Field::Bytes(sub)) => graph_types(sub, out)?,
            (14 | 15, Field::Bytes(proto)) => type_proto_types(proto, out)?,
            _ => {}
        }
    }
    Ok(())
}

pub fn model_types(model: &[u8]) -> Result<BTreeSet<&'static str>, String> {
    let mut out = BTreeSet::new();
    for (number, field) in fields(model)? {
        if let (7, Field::Bytes(graph)) = (number, field) {
            graph_types(graph, &mut out)?;
        }
    }
    Ok(out)
}

pub const BUILD_OPTIONS: &[&str] = &[
    "--enable_reduced_operator_type_support",
    "--disable_types",
    "float4",
    "float8",
    "optional",
    "sparsetensor",
    "string",
    "--disable_rtti",
];

pub fn build_folder(config: &[u8], options: &[&str]) -> String {
    use sha2::{Digest, Sha256};
    let mut hash = Sha256::new();
    hash.update(config);
    for option in options {
        hash.update([0]);
        hash.update(option.as_bytes());
    }
    format!("build-{VERSION}-{}", &hex::encode(hash.finalize())[..12])
}

pub fn dependency_sources(deps: &std::path::Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(deps) else {
        return Vec::new();
    };
    let mut out: Vec<String> = entries
        .flatten()
        .filter(|entry| entry.path().is_dir())
        .filter_map(|entry| {
            let name = entry.file_name().to_str()?.strip_suffix("-src")?.to_owned();
            Some(format!(
                "FETCHCONTENT_SOURCE_DIR_{}={}",
                name.to_ascii_uppercase(),
                entry.path().display()
            ))
        })
        .collect();
    out.sort();
    out
}

pub type ModelOps = (BTreeMap<String, u64>, BTreeSet<(String, String)>);

pub fn model_ops(model: &[u8]) -> Result<ModelOps, String> {
    let mut opsets = BTreeMap::new();
    let mut ops = BTreeSet::new();
    for (number, field) in fields(model)? {
        match (number, field) {
            (7, Field::Bytes(graph)) => graph_ops(graph, &mut ops)?,
            (8, Field::Bytes(opset)) => {
                let (mut domain, mut version) = (String::new(), 0);
                for (number, field) in fields(opset)? {
                    match (number, field) {
                        (1, Field::Bytes(b)) => domain = text(b)?,
                        (2, Field::Varint(v)) => version = v,
                        _ => {}
                    }
                }
                opsets.insert(domain, version);
            }
            _ => {}
        }
    }
    Ok((opsets, ops))
}

pub fn ops_config(models: &[Vec<u8>]) -> Result<String, String> {
    let mut lines: BTreeMap<(String, u64), BTreeSet<String>> = BTreeMap::new();
    let mut types = BTreeSet::new();
    for model in models {
        types.extend(model_types(model)?);
        let (opsets, ops) = model_ops(model)?;
        for (domain, op) in ops {
            let opset = *opsets
                .get(&domain)
                .ok_or_else(|| format!("no opset of the domain “{domain}” for {op}"))?;
            let name = if domain.is_empty() {
                "ai.onnx".to_owned()
            } else {
                domain
            };
            lines.entry((name, opset)).or_default().insert(op);
        }
    }
    let mut out = String::from("# The operators of the voices of Readwyn: tools/ort-build ops.\n");
    if !types.is_empty() {
        out.push_str(&format!(
            "!globally_allowed_types;{}\n",
            types.into_iter().collect::<Vec<_>>().join(",")
        ));
    }
    for ((domain, opset), ops) in lines {
        out.push_str(&format!(
            "{domain};{opset};{}\n",
            ops.into_iter().collect::<Vec<_>>().join(",")
        ));
    }
    Ok(out)
}

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;
