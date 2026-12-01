use sovereign_sanitize::{contain_path, has_traversal, neutralize_formula, sanitize_csv_field, scrub_ansi};

#[test]
fn golden_path_preserves_clean_text_and_paths() {
    assert_eq!(scrub_ansi("hello\tworld\n"), "hello\tworld\n");
    assert_eq!(neutralize_formula("RMediaTech LLC"), "RMediaTech LLC");
    let tmp = tempfile::tempdir().unwrap();
    let joined = contain_path(tmp.path(), "logs/app.log").unwrap();
    assert!(joined.ends_with("logs/app.log"));
}

#[test]
fn adversarial_red_crucible_blocks_ansi_formula_and_traversal() {
    assert_eq!(scrub_ansi("\x1b[31;1mALERT\x1b[0m \x1b]0;evil\x07ok\x00"), "ALERT ok");
    assert_eq!(neutralize_formula("=CMD|' /C calc'!A0"), "'=CMD|' /C calc'!A0");
    assert_eq!(neutralize_formula("  +SUM(A1:A2)"), "'  +SUM(A1:A2)");
    assert_eq!(neutralize_formula("-1+1"), "'-1+1");
    assert_eq!(neutralize_formula("@IMPORTXML"), "'@IMPORTXML");
    assert_eq!(sanitize_csv_field("=éééé", 5), "'=é");
    assert!(has_traversal("../etc/passwd"));
    assert!(has_traversal("foo\\..\\bar"));
    assert!(has_traversal("bad\0path"));
    let tmp = tempfile::tempdir().unwrap();
    assert!(contain_path(tmp.path(), "../../etc/shadow").is_err());
    assert!(contain_path(tmp.path(), "/etc/passwd").is_err());
}

#[test]
fn environmental_chaos_large_ansi_stream_bounded() {
    let payload = "\x1b[38;5;196mFLOOD\x1b[0m".repeat(50_000);
    let cleaned = scrub_ansi(&payload);
    assert_eq!(cleaned.len(), 5 * 50_000);
    assert!(!cleaned.contains('\x1b'));
}
