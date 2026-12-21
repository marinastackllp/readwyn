use super::*;

const SAMPLE: &[MaterialFile] = &[
    MaterialFile {
        path: "packed/a.rwt",
        size: 10,
        sha256: "aa",
        tiers: 0b0001,
    },
    MaterialFile {
        path: "packed/b.rwt",
        size: 20,
        sha256: "bb",
        tiers: 0b1110,
    },
];

#[test]
fn a_file_belongs_to_the_tiers_of_its_bits() {
    assert!(SAMPLE[0].used_by(Tier::Nook));
    assert!(!SAMPLE[0].used_by(Tier::Home));
    assert!(SAMPLE[1].used_by(Tier::Hall));
    assert!(!SAMPLE[1].used_by(Tier::Nook));
    assert_eq!(tier_bit(Tier::Nook), 1);
    assert_eq!(tier_bit(Tier::Hall), 8);
}

/// The server names each file by the SHA-256 of its data: a file never changes at its address,
/// and the two sets share the files that they both use.
#[test]
fn the_address_of_a_file_is_its_hash() {
    assert_eq!(
        SAMPLE[0].url(),
        "https://downloads.readwyn.com/library3d/aa"
    );
    assert_eq!(MaterialSet::Linux.id(), "linux");
}

/// Each file of a set is in the table once, with a hash, for at least one tier, and every
/// tier needs files: the table is the output of `render -- publish`.
#[test]
fn every_file_of_the_table_is_pinned_and_used() {
    for set in [MaterialSet::Mac, MaterialSet::Linux] {
        let files = set.files();
        let mut paths: Vec<&str> = files.iter().map(|f| f.path).collect();
        paths.sort_unstable();
        paths.dedup();
        assert_eq!(paths.len(), files.len(), "{}", set.id());
        for f in files {
            assert_eq!(f.sha256.len(), 64, "{}", f.path);
            assert!(f.size > 0, "{}", f.path);
            assert!(f.tiers != 0 && f.tiers < 16, "{}", f.path);
            assert!(
                !f.path.starts_with('/') && !f.path.contains(".."),
                "{}",
                f.path
            );
        }
        for tier in Tier::ALL {
            assert!(set.tier_files(tier).count() > 0, "{} {tier:?}", set.id());
        }
    }
}

/// A larger tier holds the rooms of a smaller one: the hall needs more than the nook.
#[test]
fn a_larger_tier_needs_more_bytes() {
    for set in [MaterialSet::Mac, MaterialSet::Linux] {
        let bytes = |tier| set.tier_files(tier).map(|f| f.size).sum::<u64>();
        assert!(bytes(Tier::Nook) < bytes(Tier::Hall), "{}", set.id());
    }
}
