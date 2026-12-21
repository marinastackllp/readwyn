use super::*;

/// The bytes of a hexadecimal string of the draft, which can wrap over lines.
fn h(text: &str) -> Vec<u8> {
    let text: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    hex::decode(text).unwrap()
}

fn scalar(text: &str) -> [u8; 32] {
    h(text).try_into().unwrap()
}

// The inputs of appendix B.3 of draft-irtf-cfrg-cpace-21.
const PRS: &[u8] = b"Password";
const CI: &str = "0b415f696e69746961746f720b425f726573706f6e646572";
const SID: &str = "7e4b4791d6a8ef019b936c79fb7f2c57";
const ADA: &[u8] = b"ADa";
const ADB: &[u8] = b"ADb";
const YA_SCALAR: &str = "da3d23700a9e5699258aef94dc060dfda5ebb61f02a5ea77fad53f4f
                             f0976d08";
const YB_SCALAR: &str = "d2316b454718c35362d83d69df6320f38578ed5984651435e2949762
                             d900b80d";
const YA: &str = "d6bac480f2c386c394efc7c47adb9925dcd2630b64f240c50f8d0eec
                      482b9157";
const YB: &str = "3ea7e0b19560d7c0b0f5734f63b955286dfa8232b5ebe63324e2d9e7
                      433f7258";
const ISK_IR: &str = "b69effbf61b51d56401c0f65601abe428de8206feaaf0e32198896dc
                          ae7b35cd2b38950a39dfd5d4a79164614c2984f7daa460b588c1e80c
                          3fa2068af7900447";

fn initiator() -> (Cpace, Vec<u8>) {
    Cpace::start_with_scalar(
        scalar(YA_SCALAR),
        PRS,
        &h(CI),
        &h(SID),
        ADA,
        Role::Initiator,
    )
}

fn responder() -> (Cpace, Vec<u8>) {
    Cpace::start_with_scalar(
        scalar(YB_SCALAR),
        PRS,
        &h(CI),
        &h(SID),
        ADB,
        Role::Responder,
    )
}

/// Appendix A.1.2 and A.1.4: the length prefix is LEB128.
#[test]
fn lv_cat_gives_the_vectors_of_the_draft() {
    assert_eq!(lv_cat(&[b""]), h("00"));
    assert_eq!(lv_cat(&[b"1234"]), h("0431323334"));
    let short: Vec<u8> = (0..127).collect();
    let long: Vec<u8> = (0..128).collect();
    assert_eq!(lv_cat(&[&short])[..2], h("7f00")[..]);
    assert_eq!(lv_cat(&[&short]).len(), 128);
    assert_eq!(lv_cat(&[&long])[..3], h("800100")[..]);
    assert_eq!(lv_cat(&[&long]).len(), 130);
    assert_eq!(
        lv_cat(&[b"1234", b"5", b"", b"678"]),
        h("043132333401350003363738")
    );
}

/// Appendix A.3.5.
#[test]
fn transcript_ir_gives_the_vectors_of_the_draft() {
    assert_eq!(
        transcript_ir(b"123", b"PartyA", b"234", b"PartyB"),
        h("03313233065061727479410332333406506172747942")
    );
    assert_eq!(
        transcript_ir(b"3456", b"PartyA", b"2345", b"PartyB"),
        h("043334353606506172747941043233343506506172747942")
    );
}

/// Appendix B.3.1: the generator string, its hash, and the generator.
#[test]
fn the_generator_is_the_one_of_the_draft() {
    let generator = generator_string(DSI, PRS, &h(CI), &h(SID), S_IN_BYTES);
    assert_eq!(
        generator,
        h("11435061636552697374726574746f3235350850617373776f726464
               00000000000000000000000000000000000000000000000000000000
               00000000000000000000000000000000000000000000000000000000
               00000000000000000000000000000000000000000000000000000000
               00000000000000000000000000000000180b415f696e69746961746f
               720b425f726573706f6e646572107e4b4791d6a8ef019b936c79fb7f
               2c57")
    );
    assert_eq!(
        Sha512::digest(&generator)[..],
        h("da6d3ddc8802fca9058755ffd3ebde08a9c2c74945901a258482a288
               b6663af06bf645c93cd1c51512307199c80e84908916d983b34af772
               05f90851a657ee27")[..]
    );
    assert_eq!(
        calculate_generator(PRS, &h(CI), &h(SID))
            .compress()
            .as_bytes()[..],
        h("222b6b195fe84b1652badb6f6a3ae3d24341e7306967f0b8115b40d5
               698c7e56")[..]
    );
}

/// Appendix B.3.2 and B.3.3: the messages Ya and Yb.
#[test]
fn the_messages_are_the_ones_of_the_draft() {
    assert_eq!(initiator().1, h(YA));
    assert_eq!(responder().1, h(YB));
}

/// Appendix B.3.4: the shared point K on both sides.
#[test]
fn the_shared_point_is_the_one_of_the_draft() {
    let k = h("80b69a8a76457ab6a4d7f887a4bf6b55a2f80ac19c333f917a05fc98
                   87c8b40f");
    let ya = Scalar::from_bytes_mod_order(scalar(YA_SCALAR));
    let yb = Scalar::from_bytes_mod_order(scalar(YB_SCALAR));
    assert_eq!(
        scalar_mult_vfy(&ya, &h(YB)).unwrap().compress().as_bytes()[..],
        k[..]
    );
    assert_eq!(
        scalar_mult_vfy(&yb, &h(YA)).unwrap().compress().as_bytes()[..],
        k[..]
    );
}

/// Appendix B.3.5: the ISK of the initiator-responder mode, on both sides.
#[test]
fn both_parties_get_the_isk_of_the_draft() {
    let (a, _) = initiator();
    let (b, _) = responder();
    let isk_a = a.finish(&h(YB), ADB).unwrap();
    let isk_b = b.finish(&h(YA), ADA).unwrap();
    assert_eq!(isk_a.isk(), &h(ISK_IR)[..]);
    assert_eq!(isk_b.isk(), &h(ISK_IR)[..]);
}

/// Appendix B.3.10: scalar_mult_vfy with a valid point.
#[test]
fn scalar_mult_vfy_gives_the_valid_vector_of_the_draft() {
    let s = Scalar::from_bytes_mod_order(scalar(
        "7cd0e075fa7955ba52c02759a6c90dbbfc10e6d40aea8d283e407d88cf538a05",
    ));
    let x = h("2c3c6b8c4f3800e7aef6864025b4ed79bd599117e427c41bd47d93d654b4a51c");
    assert_eq!(
        scalar_mult_vfy(&s, &x).unwrap().compress().as_bytes()[..],
        h("7c13645fe790a468f62c39beb7388e541d8405d1ade69d1778c5fe3e7f6b600e")[..]
    );
}

/// Appendix B.3.11: an invalid encoding and the identity make the run abort, on both sides.
#[test]
fn an_invalid_or_identity_message_fails() {
    let not_a_point = h("2b3c6b8c4f3800e7aef6864025b4ed79bd599117e427c41bd47d93d654b4a51c");
    let identity = [0u8; 32];
    let s = Scalar::from_bytes_mod_order(scalar(
        "7cd0e075fa7955ba52c02759a6c90dbbfc10e6d40aea8d283e407d88cf538a05",
    ));
    assert!(scalar_mult_vfy(&s, &not_a_point).is_none());
    assert!(scalar_mult_vfy(&s, &identity).is_none());

    assert_eq!(
        initiator().0.finish(&not_a_point, ADB).err(),
        Some(CpaceError::NotAPoint)
    );
    assert_eq!(
        responder().0.finish(&not_a_point, ADA).err(),
        Some(CpaceError::NotAPoint)
    );
    assert_eq!(
        initiator().0.finish(&identity, ADB).err(),
        Some(CpaceError::Identity)
    );
    assert_eq!(
        responder().0.finish(&identity, ADA).err(),
        Some(CpaceError::Identity)
    );
    assert_eq!(
        initiator().0.finish(&h(YB)[..31], ADB).err(),
        Some(CpaceError::Length)
    );
    assert_eq!(
        initiator().0.finish(&[h(YB), vec![0]].concat(), ADB).err(),
        Some(CpaceError::Length)
    );
}

/// Section 10.4: the tag of each role is HMAC-SHA-512 under SHA-512("CPaceMac" || sid ||
/// ISK) over the length-value encoding of the message and the associated data of that role.
#[test]
fn the_confirmation_is_the_one_of_section_10_4() {
    let key = initiator().0.finish(&h(YB), ADB).unwrap();
    let mac_key = Sha512::digest([&b"CPaceMac"[..], &h(SID), &h(ISK_IR)].concat());
    let tag = |message: &[u8], ad: &[u8]| {
        let mut mac = HmacSha512::new_from_slice(&mac_key).unwrap();
        mac.update(&lv_cat(&[message, ad]));
        mac.finalize().into_bytes().to_vec()
    };
    assert_eq!(key.confirmation(Role::Initiator), tag(&h(YA), ADA));
    assert_eq!(key.confirmation(Role::Responder), tag(&h(YB), ADB));
    assert_eq!(key.confirmation(Role::Initiator).len(), 64);
}

#[test]
fn each_side_accepts_the_tag_of_the_other_role_only() {
    let a = initiator().0.finish(&h(YB), ADB).unwrap();
    let b = responder().0.finish(&h(YA), ADA).unwrap();
    let tag_a = a.confirmation(Role::Initiator);
    let tag_b = b.confirmation(Role::Responder);
    assert!(b.verify_confirmation(Role::Initiator, &tag_a));
    assert!(a.verify_confirmation(Role::Responder, &tag_b));
    // A tag sent back to its own sender (a reflection) does not pass as the peer's tag.
    assert!(!a.verify_confirmation(Role::Responder, &tag_a));
    assert!(!b.verify_confirmation(Role::Initiator, &tag_b));
    assert!(!b.verify_confirmation(Role::Initiator, &tag_a[..32]));
    assert!(!b.verify_confirmation(Role::Initiator, &[]));
    let mut changed = tag_a.clone();
    changed[0] ^= 1;
    assert!(!b.verify_confirmation(Role::Initiator, &changed));
}

#[test]
fn a_wrong_code_gives_another_isk_and_a_failed_confirmation() {
    let (a, ya) = Cpace::start(b"123456", b"ci", b"exporter", b"client", Role::Initiator);
    let (b, yb) = Cpace::start(b"123457", b"ci", b"exporter", b"server", Role::Responder);
    let a = a.finish(&yb, b"server").unwrap();
    let b = b.finish(&ya, b"client").unwrap();
    assert_ne!(a.isk(), b.isk());
    assert!(!b.verify_confirmation(Role::Initiator, &a.confirmation(Role::Initiator)));
    assert!(!a.verify_confirmation(Role::Responder, &b.confirmation(Role::Responder)));
}

#[test]
fn the_right_code_with_random_scalars_gives_one_isk() {
    let (a, ya) = Cpace::start(b"123456", b"ci", b"exporter", b"client", Role::Initiator);
    let (b, yb) = Cpace::start(b"123456", b"ci", b"exporter", b"server", Role::Responder);
    assert_eq!(ya.len(), 32);
    assert_ne!(ya, yb);
    let a = a.finish(&yb, b"server").unwrap();
    let b = b.finish(&ya, b"client").unwrap();
    assert_eq!(a.isk(), b.isk());
    assert_eq!(a.isk().len(), 64);
    assert!(b.verify_confirmation(Role::Initiator, &a.confirmation(Role::Initiator)));
    assert!(a.verify_confirmation(Role::Responder, &b.confirmation(Role::Responder)));
}

#[test]
fn another_sid_ci_or_associated_data_gives_another_isk() {
    let isk = |prs: &[u8], ci: &[u8], sid: &[u8], ad_b_seen_by_a: &[u8]| {
        let (a, _) =
            Cpace::start_with_scalar(scalar(YA_SCALAR), prs, ci, sid, ADA, Role::Initiator);
        let (_, yb) = Cpace::start_with_scalar(
            scalar(YB_SCALAR),
            PRS,
            &h(CI),
            &h(SID),
            ADB,
            Role::Responder,
        );
        a.finish(&yb, ad_b_seen_by_a).unwrap().isk().to_vec()
    };
    assert_eq!(isk(PRS, &h(CI), &h(SID), ADB), h(ISK_IR));
    assert_ne!(isk(PRS, &h(CI), b"another exporter", ADB), h(ISK_IR));
    assert_ne!(isk(PRS, b"another channel", &h(SID), ADB), h(ISK_IR));
    assert_ne!(isk(b"Passwore", &h(CI), &h(SID), ADB), h(ISK_IR));
    assert_ne!(isk(PRS, &h(CI), &h(SID), b"ADc"), h(ISK_IR));
}

/// Section 8.3: the scalar is 32 random bytes with the bits above bit 251 cleared.
#[test]
fn a_sampled_scalar_has_252_bits_and_differs_each_time() {
    let first = sample_scalar();
    let second = sample_scalar();
    assert_ne!(first, second);
    for _ in 0..64 {
        assert_eq!(sample_scalar()[31] & 0xf0, 0);
    }
}
