# mit-commit

A library to parse commit messages in git hooks

``` rust
use indoc::indoc;
use mit_commit::{Bodies, CommitMessage, Subject};

let message = CommitMessage::from(indoc!(
    "
    Update bashrc to include kubernetes completions

    This should make it easier to deploy things for the developers.
    Benchmarked with Hyperfine, no noticable performance decrease.

    ; Bitte geben Sie eine Commit-Beschreibung f\u{00FC}r Ihre \u{00E4}nderungen ein. Zeilen,
    ; die mit ';' beginnen, werden ignoriert, und eine leere Beschreibung
    ; bricht den Commit ab.
    ;
    ; Datum:            Sat Jun 27 21:40:14 2020 +0200
    ;
    ; Auf Branch master
    ;
    ; Initialer Commit
    ;
    ; Zum Commit vorgemerkte \u{00E4}nderungen:
    ;    neue Datei:     .bashrc
    ;"
));
assert_eq!(
    message.get_subject(),
    Subject::from("Update bashrc to include kubernetes completions")
)
```

Read more at [Docs.rs](https://docs.rs/mit-commit/) or visit the [GitHub repository](https://github.com/PurpleBooth/mit-commit)

## Verifying a release

Every [release](https://github.com/PurpleBooth/mit-commit/releases) carries a Sigstore bundle for the `.crate` file that crates.io serves, signed with a key whose public half is published next to it as `cosign.pub`. With [cosign](https://github.com/sigstore/cosign) installed, set `version` to the release you want to check and run:

```sh
version=<version>
crate="mit_commit-$version.crate"
base="https://github.com/PurpleBooth/mit-commit/releases/download/v$version"
curl -sSfL -o "$crate" "https://crates.io/api/v1/crates/mit-commit/$version/download"
curl -sSfL -O "$base/$crate.sigstore.json" -O "$base/cosign.pub"
cosign verify-blob --bundle "$crate.sigstore.json" --key cosign.pub "$crate"
```
