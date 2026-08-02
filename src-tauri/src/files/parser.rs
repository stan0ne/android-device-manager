use crate::files::types::FileEntry;

/// Parse `ls -la` output into structured file entries.
///
/// Lines follow the standard layout: permissions, links, owner, group, size,
/// then a date (month, day, time|year) and the entry name. Symlink targets
/// (`name -> target`) are trimmed to the link name. `.` and `..` are skipped.
pub fn parse_ls_output(output: &str) -> Vec<FileEntry> {
    let mut entries: Vec<FileEntry> = Vec::new();

    for line in output.lines() {
        let tokens: Vec<&str> = line.split_whitespace().collect();

        // Need at least: perms, links, owner, group, size, plus date + name.
        if tokens.len() < 6 {
            continue;
        }

        let perms: &str = tokens[0];
        if perms.len() < 10 {
            continue;
        }

        let size: u64 = tokens[4].parse().unwrap_or(0);

        // Date layout after the size field varies by locale/format:
        //   - ISO style: `2026-07-09 11:27 name` (date token starts with a digit)
        //   - Month name: `Jul 9 11:27 name` or `Jul 9 2023 name` (3 date tokens)
        let name_start: usize = if tokens[5]
            .chars()
            .next()
            .map(|c| c.is_ascii_digit())
            .unwrap_or(false)
        {
            7
        } else {
            8
        };

        if tokens.len() <= name_start {
            continue;
        }

        let mut name: String = tokens[name_start..].join(" ");

        let is_symlink: bool = perms.starts_with('l');
        if is_symlink {
            if let Some(index) = name.find(" -> ") {
                name = name[..index].to_string();
            }
        }

        if name == "." || name == ".." {
            continue;
        }

        let is_dir: bool = perms.starts_with('d');

        entries.push(FileEntry {
            name,
            path: String::new(),
            is_dir,
            is_symlink,
            size,
            permissions: perms.to_string(),
        });
    }

    entries
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_ls_output_reads_files_and_directories() {
        let output: &str = concat!(
            "drwxr-xr-x 2 root root 4096 Jan 1 00:00 Documents\n",
            "-rw-r--r-- 1 root root 1234 Jan 1 12:30 notes.txt\n",
            "lrwxrwxrwx 1 root root   10 Jan 1 00:00 link -> target\n",
            "drwxr-xr-x 2 root root 4096 Jan 1 00:00 .\n",
            "drwxr-xr-x 2 root root 4096 Jan 1 00:00 ..\n",
        );

        let entries: Vec<FileEntry> = parse_ls_output(output);

        assert_eq!(entries.len(), 3);
        assert!(entries[0].is_dir);
        assert_eq!(entries[0].name, "Documents");
        assert!(!entries[1].is_dir);
        assert_eq!(entries[1].size, 1234);
        assert_eq!(entries[1].name, "notes.txt");
        assert!(entries[2].is_symlink);
        assert_eq!(entries[2].name, "link");
    }

    #[test]
    fn parse_ls_output_handles_iso_date_format() {
        let output: &str = concat!(
            "total 26\n",
            "drwxrwx--x 4 root sdcard_rw 3488 2021-04-18 20:06 Android\n",
            "-rw-r--r-- 1 root root 1234 2026-07-09 11:27 my notes.txt\n",
        );

        let entries: Vec<FileEntry> = parse_ls_output(output);

        assert_eq!(entries.len(), 2);
        assert!(entries[0].is_dir);
        assert_eq!(entries[0].name, "Android");
        assert!(!entries[1].is_dir);
        assert_eq!(entries[1].size, 1234);
        assert_eq!(entries[1].name, "my notes.txt");
    }

    #[test]
    fn fixture_ls_sdcard_parses_mixed_iso_and_month_dates() {
        // Mixed date styles (ISO + month-name) appear across Android versions;
        // both must parse without dropping entries or mis-trimming names.
        const FIXTURE: &str = include_str!("../../tests/fixtures/ls_sdcard.txt");
        let entries: Vec<FileEntry> = parse_ls_output(FIXTURE);

        assert_eq!(entries.len(), 6);

        let android = entries
            .iter()
            .find(|e| e.name == "Android")
            .expect("Android dir");
        assert!(android.is_dir);
        assert_eq!(android.size, 3488);

        let notes = entries
            .iter()
            .find(|e| e.name == "my notes.txt")
            .expect("notes file");
        assert!(!notes.is_dir);
        assert_eq!(notes.size, 1024);

        let link = entries.iter().find(|e| e.name == "link").expect("symlink");
        assert!(link.is_symlink);

        let docs = entries
            .iter()
            .find(|e| e.name == "Documents")
            .expect("Docs dir");
        assert!(docs.is_dir);

        let archive = entries
            .iter()
            .find(|e| e.name == "archive.tar.gz")
            .expect("archive file");
        assert_eq!(archive.size, 2048);
    }
}
