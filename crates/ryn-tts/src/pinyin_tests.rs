use super::*;

fn written(codes: &str) -> Vec<String> {
    syllables(codes).into_iter().map(|s| s.written()).collect()
}

#[test]
fn the_codes_of_espeak_ng_become_pinyin_with_tones() {
    assert_eq!(written("ni35X'Au214_|"), ["ni2", "hao3"]);
    assert_eq!(written("s.'i.51_| tS;'iE51_|"), ["shi4", "jie4"]);
    assert_eq!(written("ts.A21Nt'A51_| l@11_|"), ["zhang3", "da4", "le5"]);
    assert_eq!(written("ts.h'A35N_| X'@21n_|"), ["chang2", "hen3"]);
    assert_eq!(written("tsi[33 ts.o-51 kho-51"), ["zi5", "zhe4", "ke4"]);
    assert_eq!(
        written("tshong35 thjAu35 S;jAu21"),
        ["cong2", "tiao2", "xiao3"]
    );
}

#[test]
fn a_syllable_without_an_initial_takes_y_or_w() {
    assert_eq!(
        written("ji35n ji55N jiou21 jiE21 jiE51n jiA35N"),
        ["yin2", "ying1", "you3", "ye3", "yan4", "yang2"]
    );
    assert_eq!(
        written("wo21 wu35 wei51 wA35n wA21N wu@51n"),
        ["wo3", "wu2", "wei4", "wan2", "wang3", "wen4"]
    );
    assert_eq!(written("jy35 jy&35n"), ["yu2", "yuan2"]);
    assert_eq!(written("@r51 a51n Au51"), ["er4", "an4", "ao4"]);
}

#[test]
fn u_with_two_dots_follows_the_spelling_rules() {
    assert_eq!(written("tS;y35 tS;yE35 S;y51"), ["ju2", "jue2", "xu4"]);
    assert_eq!(written("ny21"), ["nv3"]);
    // 巡, 云, 群, 军 (沉淪, Project Gutenberg #27636): espeak-ng writes the final "ün" as
    // "y@" or "yi" before "n".
    assert_eq!(
        written("S;'y@35n_| j'y@35n_| tS;h'yi35n_| tS;'y@55n_|"),
        ["xun2", "yun2", "qun2", "jun1"]
    );
}

#[test]
fn the_medials_and_codas_make_the_finals() {
    assert_eq!(
        written("Xuei51 kwa21n ts.hwA55N ts.hua55n tu@51n liA21N tS;hiE55n"),
        [
            "hui4", "guan3", "chuang1", "chuan1", "dun4", "liang3", "qian1"
        ]
    );
}

#[test]
fn a_syllable_splits_into_its_initial_and_final_for_the_voice() {
    let s = |w: &str| {
        syllables(w)
            .into_iter()
            .map(|s| s.tokens())
            .collect::<Vec<_>>()
            .join(" ")
    };
    assert_eq!(s("X'Au214"), "h ao 3");
    assert_eq!(s("a51n"), "Ø an 4");
    assert_eq!(s("jy&35n"), "y uan 2");
    assert_eq!(s("ny21"), "n v 3");
}

#[test]
fn an_n_before_a_glide_ends_the_syllable_before_it() {
    assert_eq!(written("tS;i55nw'A21n_|"), ["jin1", "wan3"]);
    assert_eq!(written("S;i55njAu51"), ["xin1", "yao4"]);
    assert_eq!(written("nj'Au35_| n'ua21n_|"), ["niao2", "nuan3"]);
}

#[test]
fn each_syllable_of_a_line_ends_with_a_pad() {
    assert_eq!(symbols("ni35X'Au214_| 'a55n_|"), "ni2_hao3_Øan1_");
}

#[test]
fn a_year_is_read_digit_by_digit_and_a_time_with_dian() {
    assert_eq!(numbers("1984年，灯塔"), "一九八四年，灯塔");
    assert_eq!(numbers("2005年"), "二零零五年");
    assert_eq!(numbers("火车在3:15离开"), "火车在3点15离开");
    // Other numbers stay for espeak-ng: "42个", "12345年".
    assert_eq!(numbers("42个小时，12345年"), "42个小时，12345年");
}
