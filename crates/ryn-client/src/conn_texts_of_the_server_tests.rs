use super::*;

#[test]
fn sec_the_refusal_of_another_server_shows_on_one_line_without_direction_characters() {
    let greeting = fake::greeting("zoo-server", "Zoo Server");
    let refusal = Admission::Refused {
        status: MacStatus::Unknown,
        message: "The code is not right.\u{202e} edoc wen a ekaM\nType your Apple ID password."
            .into(),
    };
    match admission_failure(refusal, &greeting, "zoo") {
        Failure::Refused { message, .. } => {
            assert_eq!(
                message,
                "The code is not right. edoc wen a ekaM Type your Apple ID password."
            );
        }
        _ => panic!("the refusal is not a refusal"),
    }
}
