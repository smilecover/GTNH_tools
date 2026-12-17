use super::*;
use anyhow::Result;

#[test]
fn english_list_excludes_deprecated_and_untrusted_protocols() -> Result<()> {
    let html = r#"<article><table><tr><th>Name</th><th>Description</th><th>Notes</th></tr>
    <tr><th><a href="https://github.com/test/one">One</a></th><td>Info</td><td>A</td></tr>
    <tr><th><a href="https://github.com/test/two">Two</a></th><td>Info</td><td>B</td></tr>
    <tr><th><a href="file:///bad">Three</a></th><td>Info</td><td>C</td></tr>
    </table></article>"#;
    let page = parse::page(0, html, "test".into())?;
    assert_eq!(page.items.len(), 2);
    assert_eq!(page.items[0].name, "One");
    assert!(parse::page(0, "<html>请稍候</html>", "test".into()).is_err());
    Ok(())
}

#[test]
fn chinese_mod_cards() -> Result<()> {
    let html = r#"<article>
    <div><b>拼音搜索</b><span>客户端</span><a href="https://github.com/test/mod">发布</a></div>
    <div><b>地图</b><span>客户端</span><a href="https://github.com/test/map">发布</a></div>
    </article>"#;
    assert_eq!(
        parse::page(0, html, "sample".into())?.items[0].name,
        "拼音搜索"
    );
    Ok(())
}

#[test]
#[ignore = "需联网读取 GTNH 英文维基与公开发布文件，只在临时目录内验证"]
fn live_sources() -> Result<()> {
    for (i, topic) in TOPICS.iter().enumerate() {
        let url = topic.english();
        let html = web::fetch(&url, 6_000_000)?;
        let page = parse::page(i, std::str::from_utf8(&html)?, url)?;
        println!(
            "{} {} 条目 / {} 段",
            topic.en,
            page.items.len(),
            page.lines.len()
        );
        if i < 2 {
            assert!(page.items.len() > 10)
        }
    }
    for (kind, project) in [
        (Kind::Mod, "eudesjuniorr/DarkTextFix"),
        (Kind::Pack, "Kuliiuu/Dark-GTNH-Reimagined"),
    ] {
        let item = Item {
            name: project.into(),
            details: String::new(),
            link: format!("https://github.com/{project}"),
        };
        let assets = crate::addons::available(kind, &item)?;
        println!("{} {}", assets[0].version, assets[0].filename);
        assert!(!assets[0].digest.is_empty());
        crate::addons::test_download(assets[0].clone())?;
    }
    Ok(())
}
