use app::open;
use domain::{PersonId, Uuid};

#[test]
fn the_data_folder_is_created_and_keeps_the_data() {
    let folder = tempfile::tempdir().unwrap();
    let data = folder.path().join("a/b");
    open(&data)
        .unwrap()
        .add_person(PersonId(Uuid(1)), "Anna")
        .unwrap();
    assert_eq!(open(&data).unwrap().household().unwrap().people.len(), 1);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&data).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o700);
    }
}
