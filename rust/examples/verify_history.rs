// Run with XDG_CONFIG_HOME pointing to a test history created by the Go CLI.
use ramzes::reports;
fn main() -> std::io::Result<()> {
    let mut n = 0;
    for id in reports::list()? {
        let r = reports::load(&id)?;
        if r.application.starts_with("RAMzes v0.2.") {
            assert!(!reports::text(&r, true).is_empty());
            assert!(!reports::text(&r, false).is_empty());
            assert!(!reports::csv(&r)?.is_empty());
            n += 1;
        }
    }
    assert!(n > 0, "No Go v0.2 reports found");
    println!("Read and exported {n} Go reports");
    Ok(())
}
