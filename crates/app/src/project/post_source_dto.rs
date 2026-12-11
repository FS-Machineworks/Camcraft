//! #6542: the file form of where a post came from. The key is written only when
//! it differs from what a file without it reads as, so every earlier file
//! saves as it was and loads with its post kept (a post other than the
//! built-in default reads as the user's pick).
//!
//! Provenance: our own design (issue #6542); no vendor material.

use crate::post_source::PostSource;
use crate::schema::PostRef;

/// The key to store: `None` when the source is what a reader infers.
pub(super) fn write(post: Option<&PostRef>, source: PostSource) -> Option<String> {
    let inferred = PostSource::inferred(post.unwrap_or(&PostRef::Builtin));
    (source != inferred).then(|| source.word().to_owned())
}

/// The source a file states, or the inferred one when it states none.
pub(super) fn read(word: Option<&str>, post: &PostRef) -> Result<PostSource, String> {
    match word {
        None => Ok(PostSource::inferred(post)),
        Some(w) => PostSource::from_word(w).ok_or_else(|| format!("unknown post source {w:?}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_inferred_source_writes_no_key_and_each_other_source_round_trips() {
        let haas = PostRef::Named("Haas".into());
        assert_eq!(write(Some(&PostRef::Builtin), PostSource::Default), None);
        assert_eq!(write(Some(&haas), PostSource::User), None);
        for (post, source) in [
            (PostRef::Builtin, PostSource::User),
            (haas.clone(), PostSource::Machine),
            (haas.clone(), PostSource::Default),
        ] {
            let word = write(Some(&post), source);
            assert_eq!(read(word.as_deref(), &post), Ok(source), "{post:?} {source:?}");
        }
        assert!(read(Some("auto"), &haas).is_err());
    }
}
