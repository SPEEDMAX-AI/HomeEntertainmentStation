//! QA O-16：首页 revision 跟库走、不跟进程走——壳只判「跟上次不一样」，
//! hub 重启后从 0 重数就会与壳手里的旧数字撞上。

use hes_store::Store;
use std::path::PathBuf;

fn temp_db(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("hes-store-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir.join("hub.db")
}

#[test]
fn the_home_revision_is_stored_and_never_goes_backwards() {
    let db = temp_db("revision");
    let store = Store::open(&db).unwrap();
    assert_eq!(
        store.reader().home_revision().unwrap(),
        0,
        "a store that never bumped the home starts at 0"
    );
    store.writer().set_home_revision(7).unwrap();
    assert_eq!(store.reader().home_revision().unwrap(), 7);

    // 小的值不写：写小了壳会以为「没变」或「回去了」。
    store.writer().set_home_revision(3).unwrap();
    assert_eq!(store.reader().home_revision().unwrap(), 7);
    store.writer().set_home_revision(8).unwrap();
    assert_eq!(store.reader().home_revision().unwrap(), 8);

    // 重新开库（= hub / 机器重启）：还是 8。
    drop(store);
    let store = Store::open(&db).unwrap();
    assert_eq!(store.reader().home_revision().unwrap(), 8);
    // 接着往上走，不从头数。
    store.writer().set_home_revision(9).unwrap();
    assert_eq!(store.reader().home_revision().unwrap(), 9);
}
