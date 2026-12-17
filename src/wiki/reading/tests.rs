use super::*;

#[test]
fn only_chinese_wiki_stays_inside() {
    assert!(internal(HOME));
    for other in [
        "http://gtnh.huijiwiki.com",
        "https://gtnh.huijiwiki.com.evil.org",
        "https://user@gtnh.huijiwiki.com",
        "file:///config",
        "javascript:alert(1)",
    ] {
        assert!(!internal(other));
    }
    let url = web::url(&search("  蒸汽 & EU+#  ").unwrap()).unwrap();
    assert_eq!(url.query_pairs().next().unwrap().1, "蒸汽 & EU+#");
    assert_eq!(search(HOME).unwrap(), HOME);
    assert!(search("https://example.com").is_err());
}

#[test]
fn saved_copy_replaces_same_page_and_rejects_empty_text() {
    let dir = tempfile::tempdir().unwrap();
    let article = |text: &str, anchor: &str| {
        Article::parse(
            serde_json::json!({
                "title":"测试", "url":format!("{HOME}#{anchor}"), "text":text
            })
            .to_string()
            .as_bytes(),
        )
    };
    assert!(article("", "一").is_err());
    for body in ["原文", "更新"] {
        article(body, body).unwrap().write(dir.path()).unwrap();
    }
    let mut entries = fs::read_dir(dir.path()).unwrap();
    let data = fs::read(entries.next().unwrap().unwrap().path()).unwrap();
    assert_eq!(Article::parse(&data).unwrap().text, "更新");
    assert!(entries.next().is_none());
}
