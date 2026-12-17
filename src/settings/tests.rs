use super::*;

#[test]
fn toggle_preserves_comments_bom_and_line_endings() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path();
    fs::create_dir_all(root.join("config/GregTech"))?;
    let path = root.join("config/GregTech/Pollution.cfg");
    let text = "\u{feff}# untouched\r\n  B:\"Activate Pollution\" = true  # note\r\n";
    fs::write(&path, text)?;
    let switch = list(root, &Page::default()).remove(0);
    let backup = switch.toggle(root)?;
    assert_eq!(fs::read_to_string(backup)?, text);
    assert_eq!(fs::read_to_string(&path)?, text.replace("true", "false"));
    assert!(switch.toggle(root).is_err());
    Ok(())
}

#[test]
fn old_pollution_and_new_wiki_rules() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path();
    fs::create_dir_all(root.join("config/GregTech"))?;
    fs::write(
        root.join("config/GregTech/GregTech.cfg"),
        "B:EnablePollution=true",
    )?;
    fs::write(root.join("config/test.cfg"), "B:Feature=false")?;
    let page = Page {
        lines: vec![
            "config/test.cfg B:Feature=true".into(),
            "config/../outside.cfg B:Bug=true".into(),
        ],
        ..Default::default()
    };
    let switches = list(root, &page);
    assert!(
        switches
            .iter()
            .any(|s| s.key == "EnablePollution" && s.value == Some(true))
    );
    assert!(
        switches
            .iter()
            .any(|s| s.key == "Feature" && s.value == Some(false))
    );
    assert!(!switches.iter().any(|s| s.key == "Bug"));
    Ok(())
}
