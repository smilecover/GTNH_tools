use super::*;

#[test]
fn protects_target_worlds_even_after_preview() -> Result<()> {
    let root = tempfile::tempdir()?;
    let req = fixture(root.path(), Mode::Local);
    let plan = inspect(req.clone(), &|_| {})?;
    put(&req.package, "saves/进度/level.dat", "keep");
    assert!(plan.run(&|_| {}).is_err());
    assert_eq!(
        fs::read_to_string(req.package.join("saves/进度/level.dat"))?,
        "keep"
    );
    assert!(inspect(req, &|_| {}).is_err());
    Ok(())
}

#[test]
fn version_guard_and_name_suggestions() {
    assert_eq!(
        version::guess(Path::new("GT_New_Horizons_2.9.2_Java_17-26.zip")),
        "2.9.2"
    );
    assert_eq!(version::guess(Path::new("GTNH 2.8.4/.minecraft")), "2.8.4");
    assert!(version::check("2.8.4", "2.8.5").is_ok());
    assert!(version::check("2.7.0", "2.9.1").is_err());
    assert!(version::check("2.8.4", "2.7.1").is_err());
    assert!(version::check("2.8.4", "1.7.10").is_err());
}

#[test]
fn rejects_overlaps_and_invalid_server_names() -> Result<()> {
    let root = tempfile::tempdir()?;
    let mut req = fixture(root.path(), Mode::Local);
    req.package = req.old.clone();
    assert!(inspect(req.clone(), &|_| {}).is_err());
    assert!(files::independent(&req.old, &req.old.join("saves")).is_err());
    put(&req.old, "server.properties", "level-name=../other");
    assert!(rules::world_name(&req.old).is_err());
    Ok(())
}

#[test]
fn missing_file_after_preview_leaves_both_instances_untouched() -> Result<()> {
    let root = tempfile::tempdir()?;
    let req = fixture(root.path(), Mode::Local);
    let plan = inspect(req.clone(), &|_| {})?;
    fs::remove_file(req.old.join("options.txt"))?;
    assert!(plan.run(&|_| {}).is_err());
    assert_eq!(fs::read_to_string(req.package.join("options.txt"))?, "new");
    assert!(req.old.join("saves/基地/level.dat").is_file());
    Ok(())
}
