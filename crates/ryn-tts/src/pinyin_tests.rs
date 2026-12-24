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
    assert_eq!(
        numbers("42个小时，12345年"),
        "42个小时，一万二千三百四十五年"
    );
}

#[test]
fn a_whole_number_is_written_in_words() {
    for (digits, words) in [
        ("1000000元", "一百万元"),
        ("1,000,000元", "一百万元"),
        ("300000000", "三亿"),
        ("100000000", "一亿"),
        ("20000人", "两万人"),
        ("12345", "一万二千三百四十五"),
        ("100000", "十万"),
        ("1100000", "一百一十万"),
        ("10005000", "一千万五千"),
        ("100010001", "一亿零一万零一"),
        ("1200000000000", "一万二千亿"),
        ("105", "一百零五"),
        ("1050", "一千零五十"),
        ("2,010页", "二千零一十页"),
        ("12345.67", "一万二千三百四十五点六七"),
        ("01012345678", "零一零一二三四五六七八"),
        ("3.14159", "3.14159"),
        ("42", "42"),
        (
            "123456789012345678901234:15",
            "一二三四五六七八九零一二三四五六七八九零一二三四:15",
        ),
    ] {
        assert_eq!(numbers(digits), words, "{digits}");
    }
}

#[test]
fn a_count_of_years_is_read_as_an_amount() {
    for (text, spoken) in [
        ("中国有5000年的历史", "中国有五千年的历史"),
        ("3000年前", "三千年前"),
        ("1000年后", "一千年后"),
        ("1500年來", "一千五百年來"),
        ("有1350年的歷史", "有一千三百五十年的歷史"),
        ("近1350年的历史。", "近一千三百五十年的历史。"),
        ("3250年前", "三千二百五十年前"),
        ("1949年的历史意义", "一九四九年的历史意义"),
        ("1949年前", "一九四九年前"),
        ("1900年前后", "一九零零年前后"),
        ("2000年来到北京", "二零零零年来到北京"),
        ("2000年，", "二零零零年，"),
        ("2208年", "二二零八年"),
    ] {
        assert_eq!(numbers(text), spoken, "{text}");
    }
}
