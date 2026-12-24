/// ensign's stamp, for the number alone: pennant's version (`ENSIGN_STAMP_VERSION`) and the commit
/// (`ENSIGN_STAMP_COMMIT`), new with every commit. A terminal app is no service: no heartbeat.
fn main() {
    ensign::build::stamp();
}
