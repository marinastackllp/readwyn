use super::*;

/// A PE32+ image in memory with one CodeView record.
fn image_with_record(guid: [u8; 16]) -> Vec<u8> {
    let mut image = vec![0u8; 0x400];
    let nt = 0x80usize;
    image[0x3c..0x40].copy_from_slice(&(nt as u32).to_le_bytes());
    image[nt..nt + 4].copy_from_slice(b"PE\0\0");
    let optional = nt + 24;
    image[optional..optional + 2].copy_from_slice(&0x20bu16.to_le_bytes());
    let debug = optional + 112 + 6 * 8;
    let entries = 0x200usize;
    image[debug..debug + 4].copy_from_slice(&(entries as u32).to_le_bytes());
    image[debug + 4..debug + 8].copy_from_slice(&56u32.to_le_bytes());
    // The first entry is of another type; the second is CodeView.
    image[entries + 12..entries + 16].copy_from_slice(&13u32.to_le_bytes());
    let second = entries + 28;
    image[second + 12..second + 16].copy_from_slice(&2u32.to_le_bytes());
    let record = 0x300usize;
    image[second + 20..second + 24].copy_from_slice(&(record as u32).to_le_bytes());
    image[record..record + 4].copy_from_slice(b"RSDS");
    image[record + 4..record + 20].copy_from_slice(&guid);
    image
}

#[test]
fn the_codeview_record_gives_the_guid_of_the_pdb_in_its_text_order() {
    let raw = [
        0x33, 0x22, 0x11, 0x00, 0x55, 0x44, 0x77, 0x66, 0x88, 0x99, 0xaa, 0xbb, 0xcc, 0xdd, 0xee,
        0xff,
    ];
    let guid = pe_codeview_guid(&image_with_record(raw)).unwrap();
    assert_eq!(uuid_text(&guid), "00112233-4455-6677-8899-AABBCCDDEEFF");
}

#[test]
fn an_image_without_a_record_or_of_another_form_has_no_guid() {
    let mut image = image_with_record([1; 16]);
    image[0x300..0x304].copy_from_slice(b"NB10");
    assert_eq!(pe_codeview_guid(&image), None);
    assert_eq!(pe_codeview_guid(&[0u8; 16]), None);
    let mut pe32 = image_with_record([1; 16]);
    pe32[0x80 + 24..0x80 + 26].copy_from_slice(&0x10bu16.to_le_bytes());
    assert_eq!(pe_codeview_guid(&pe32), None);
}

#[test]
fn the_name_of_a_report_gives_its_process_id() {
    let name = report_name("app", 1_700_000_000, 4321);
    assert_eq!(pid_of_report(&name), Some(4321));
    assert_eq!(pid_of_report(&format!("{name}{PENDING}")), None);
    assert_eq!(pid_of_report("readwyn-x.txt"), None);
}

#[cfg(windows)]
#[test]
fn the_main_image_of_windows_has_the_guid_of_its_pdb() {
    let image = main_image().unwrap();
    assert!(image.load_address > 0);
    assert!(image.uuid.is_some());
}
