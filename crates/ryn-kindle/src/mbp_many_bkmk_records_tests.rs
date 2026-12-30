use super::tests::{bpar, file};
use super::*;

fn header(position: u32) -> Vec<u8> {
    let mut c = vec![0u8; 52];
    c[0..4].copy_from_slice(b"EBAR");
    c[4..8].copy_from_slice(&1u32.to_be_bytes());
    c[12..16].copy_from_slice(b"EBVS");
    c[0x2C..0x30].copy_from_slice(&position.to_be_bytes());
    c[0x30..0x34].copy_from_slice(&1u32.to_be_bytes());
    c
}

fn utf16(text: &str) -> Vec<u8> {
    text.encode_utf16().flat_map(|u| u.to_be_bytes()).collect()
}

fn bkmk(start: u32, end: u32, position: u32) -> Vec<u8> {
    [start, end, position, 0x1C]
        .iter()
        .flat_map(|v| v.to_be_bytes())
        .collect()
}

#[test]
fn many_bkmk_records_of_one_position_move_its_annotations_once() {
    const COUNT: u32 = 250;
    let of_count = |count: u32| {
        let mut records: Vec<(&[u8; 4], Vec<u8>, u32)> = vec![(b"BPAR", bpar(43, 1), 0)];
        for i in 0..count {
            records.push((b"DATA", header(53), 2 * i + 1));
            records.push((b"DATA", utf16("The harbor"), 2 * i + 2));
        }
        for _ in 0..count {
            records.push((b"BKMK", bkmk(43, 53, 53), 0));
        }
        records.push((b"DATA", header(53), 2 * count + 1));
        records.push((b"DATA", utf16("The second"), 2 * count + 2));
        records.push((b"BKMK", bkmk(60, 70, 53), 0));
        (count as usize, file("Harbor_PAR", &records, 1))
    };
    let (small, large) = (of_count(COUNT), of_count(4 * COUNT));
    ryn_test_rules::cpu::assert_linear(
        "the read of many BKMK records of one position",
        COUNT as usize,
        |count| if count == small.0 { &small } else { &large },
        |(count, data)| {
            let mbp = read(data).unwrap();
            let (last, moved) = mbp.annotations.split_last().unwrap();
            assert_eq!(moved.len(), *count);
            assert!(moved.iter().all(|a| (a.start, a.end) == (43, Some(53))));
            assert_eq!(
                (last.start, last.end, last.text.as_str()),
                (60, Some(70), "The second")
            );
        },
    );
}
