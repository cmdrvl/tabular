fn has_native_gate_before(source: &str, needle: &str) -> bool {
    let lines: Vec<&str> = source.lines().collect();
    let Some(item) = lines.iter().position(|line| line.contains(needle)) else {
        return false;
    };
    lines[..item]
        .iter()
        .rev()
        .take(4)
        .any(|line| line.trim() == "#[cfg(feature = \"native\")]")
}

fn assert_native_gate(path: &str, needle: &str) {
    let source = std::fs::read_to_string(path).expect("source file");
    assert!(
        has_native_gate_before(&source, needle),
        "{path}: {needle} must be behind the native feature"
    );
}

#[test]
fn path_entrypoints_are_native_only() {
    let root = env!("CARGO_MANIFEST_DIR");
    assert_native_gate(&format!("{root}/src/lib.rs"), "pub fn open(path:");
    assert_native_gate(&format!("{root}/src/detect.rs"), "pub(crate) fn sniff(");
    assert_native_gate(&format!("{root}/src/detect.rs"), "pub(crate) fn resolve(");
    assert_native_gate(
        &format!("{root}/src/csv_reader.rs"),
        "pub(crate) fn open(path:",
    );
    assert_native_gate(
        &format!("{root}/src/jsonl_reader.rs"),
        "pub(crate) fn open(path:",
    );
    assert_native_gate(
        &format!("{root}/src/parquet_reader.rs"),
        "pub(crate) fn open(path:",
    );
    assert_native_gate(&format!("{root}/src/xlsx_reader.rs"), "pub(crate) fn open(");
}

#[test]
fn bytes_api_works_without_native_feature() {
    let mut table = cmdrvl_tabular::open_bytes(
        b"id,value\n1,ready\n".to_vec(),
        Some("input.csv"),
        &cmdrvl_tabular::OpenOptions::default(),
    )
    .expect("bytes input");
    assert_eq!(table.headers(), &[b"id".to_vec(), b"value".to_vec()]);
    let rows: Vec<_> = table.rows().collect::<Result<_, _>>().expect("rows");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].cells[0].as_bytes(), b"1");
    assert_eq!(rows[0].cells[1].as_bytes(), b"ready");
}
