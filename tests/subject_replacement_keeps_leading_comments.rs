use indoc::indoc;
use mit_commit::CommitMessage;

#[test]
fn replacing_the_subject_keeps_leading_comments() {
    let commit = CommitMessage::from(indoc!(
        "
        ; comment line from the template
        Real Subject

        body here
        "
    ));

    let commit = commit.with_subject("New Subject".into());

    assert_eq!(commit.get_subject(), "New Subject".into());
    let message: String = commit.into();
    assert_eq!(
        message,
        indoc!(
            "
            ; comment line from the template
            New Subject

            body here
            "
        )
    );
}

#[test]
fn replacing_the_subject_on_a_comment_only_message_adds_one() {
    let commit = CommitMessage::from(indoc!(
        "
        ; only comments, no subject yet
        "
    ));

    let commit = commit.with_subject("New Subject".into());

    assert_eq!(commit.get_subject(), "New Subject".into());
}
