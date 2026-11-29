//! Counting the working tree's files from `git status --porcelain=v1 -z`.

/// The working tree's files by kind.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FileCounts {
    pub added: u64,
    pub modified: u64,
    pub deleted: u64,
    pub new: u64,
}

/// Counts the records of `git status --porcelain=v1 -z` output.
pub fn count(porcelain: &[u8]) -> FileCounts {
    let mut counts = FileCounts::default();
    let mut source_next = false;
    for field in porcelain.split(|&b| b == 0).filter(|f| !f.is_empty()) {
        if source_next {
            // A rename or copy record carries its source path as the next field.
            source_next = false;
            continue;
        }
        let field = String::from_utf8_lossy(field);
        let mut chars = field.chars();
        let (Some(x), Some(y), Some(_), Some(_)) =
            (chars.next(), chars.next(), chars.next(), chars.next())
        else {
            continue;
        };
        let renamed = matches!(x, 'R' | 'C');
        source_next = renamed;
        if x == '?' && y == '?' {
            counts.new += 1;
        } else if x == 'D' || y == 'D' {
            counts.deleted += 1;
        } else if x == 'A' || y == 'A' || renamed {
            counts.added += 1;
        } else {
            counts.modified += 1;
        }
    }
    counts
}

#[cfg(test)]
mod tests {
    use super::*;

    fn counts(added: u64, modified: u64, deleted: u64, new: u64) -> FileCounts {
        FileCounts {
            added,
            modified,
            deleted,
            new,
        }
    }

    #[test]
    fn a_rename_counts_once_as_added() {
        assert_eq!(count(b"R  new.txt\0old.txt\0"), counts(1, 0, 0, 0));
    }

    #[test]
    fn a_record_with_d_counts_as_deleted() {
        assert_eq!(count(b"AD gone.txt\0"), counts(0, 0, 1, 0));
    }

    #[test]
    fn untracked_counts_as_new() {
        assert_eq!(count(b"?? two words.txt\0"), counts(0, 0, 0, 1));
    }

    #[test]
    fn empty_output_counts_nothing() {
        assert_eq!(count(b""), FileCounts::default());
        assert_eq!(count(b"\0\0"), FileCounts::default());
    }

    #[test]
    fn other_records_count_as_modified() {
        assert_eq!(count(b" M a\0MM b\0"), counts(0, 2, 0, 0));
    }

    #[test]
    fn a_copy_skips_its_source_and_short_fields_are_skipped() {
        assert_eq!(count(b"C  copy\0orig\0M \0 M x\0"), counts(1, 1, 0, 0));
    }
}
