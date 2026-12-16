use ja2_formats::{Error, Slf};
use std::path::{Path, PathBuf};
use std::process::Command;

// Independent disk offsets and payloads from native-core/VFS_FIXTURES.md.
fn fixture(prefix: &str, records: &[(&str, &[u8], u8)]) -> Vec<u8> {
    let mut bytes = vec![0; 532];
    bytes[..22].copy_from_slice(b"Synthetic P710 fixture");
    bytes[256..256 + prefix.len()].copy_from_slice(prefix.as_bytes());
    bytes[512..516].copy_from_slice(&(records.len() as i32).to_le_bytes());
    let used = records.iter().filter(|r| r.2 == 0).count() as i32;
    bytes[516..520].copy_from_slice(&used.to_le_bytes());
    bytes[522..524].copy_from_slice(&0x0200u16.to_le_bytes());
    bytes[524] = 1;
    let mut directory = Vec::new();
    for &(name, data, state) in records {
        let mut record = [0; 280];
        record[..name.len()].copy_from_slice(name.as_bytes());
        record[256..260].copy_from_slice(&(bytes.len() as u32).to_le_bytes());
        record[260..264].copy_from_slice(&(data.len() as u32).to_le_bytes());
        record[264] = state;
        bytes.extend_from_slice(data);
        directory.extend_from_slice(&record);
    }
    bytes.extend(directory);
    bytes
}

// compare.sh opts in. Each test thread uses its own file in the temporary build.
fn oracle(bytes: &[u8], query: Option<&str>, status: i32, expected: &[u8]) {
    let Some(exe) = std::env::var_os("SLF_ORACLE") else {
        return;
    };
    let dir = Path::new(&exe).parent().unwrap();
    let file = dir.join(format!("{}.slf", std::thread::current().name().unwrap()));
    std::fs::write(&file, bytes).unwrap();
    check_oracle(Path::new(&exe), &file, query, status, expected);
}

fn check_oracle(exe: &Path, file: &Path, query: Option<&str>, status: i32, expected: &[u8]) {
    let output = Command::new(exe)
        .current_dir(exe.parent().unwrap())
        .arg(file)
        .args(query)
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(status),
        "{file:?} {query:?} {output:?}"
    );
    if status == 0 {
        assert_eq!(output.stdout, expected, "{file:?} {query:?}");
    }
}

fn rejected(bytes: &[u8], error: Error) {
    assert_eq!(Slf::open(bytes).err(), Some(error));
    oracle(bytes, None, 2, &[]);
}

fn member(bytes: &[u8], query: &str, expected: Option<&[u8]>) {
    assert_eq!(
        Slf::open(bytes).unwrap().read(query),
        expected.ok_or(Error::NotFound)
    );
    oracle(
        bytes,
        Some(query),
        if expected.is_some() { 0 } else { 3 },
        expected.unwrap_or_default(),
    );
}

// Fixed expectations for both the standalone fixtures and the native files.
type Query = (&'static str, Option<&'static [u8]>);
const MIXED: Option<&[u8]> = Some(b"slf mixed payload\n");
const VALID: &[Query] = &[
    ("Archive/Mixed.TXT", MIXED),
    ("archive/mixed.txt", MIXED),
    (r"ARCHIVE\MIXED.txt", MIXED),
    (r"ARCHIVE\MIXED.TXT", MIXED),
    ("./Archive//Mixed.TXT", MIXED),
    ("Archive/Sub/../Mixed.TXT", MIXED),
    ("Archive/Grüße.txt", Some(b"slf unicode payload\n")),
    ("Archive/Deleted.txt", None),
    ("Archive/Old.txt", None),
    ("Archive/Absent.txt", None),
    ("Archive/Missing.txt", None),
    ("Archive/GrÜße.txt", None),
];
const PREFIXED: &[Query] = &[
    ("Prefix/Inner.TXT", Some(b"prefixed payload\n")),
    ("Inner.TXT", None),
];
const EMPTY: &[Query] = &[("missing", None)];

#[test]
fn active_members() {
    let bytes = fixture(
        "",
        &[
            (r"Archive\Mixed.TXT", b"slf mixed payload\n", 0),
            (r"Archive\Grüße.txt", b"slf unicode payload\n", 0),
            (
                r"Archive\Deleted.txt",
                b"deleted bytes must stay invisible\n",
                255,
            ),
            (r"Archive\Old.txt", b"old bytes must stay invisible\n", 1),
            (
                r"Archive\Absent.txt",
                b"absent bytes must stay invisible\n",
                254,
            ),
        ],
    );
    let slf = Slf::open(&bytes).unwrap();
    let info: Vec<_> = slf
        .entries()
        .map(|e| (e.path.as_str(), e.offset, e.length))
        .collect();
    assert_eq!(
        info,
        [
            ("Archive/Grüße.txt", 550, 20),
            ("Archive/Mixed.TXT", 532, 18)
        ]
    );
    for &(query, expected) in VALID {
        member(&bytes, query, expected);
    }
}

#[test]
fn prefix_and_empty_library() {
    let prefixed = fixture("Prefix\\", &[("Inner.TXT", b"prefixed payload\n", 0)]);
    let empty = fixture("", &[]);
    assert_eq!(Slf::open(&empty).unwrap().entries().len(), 0);
    for (bytes, queries) in [(prefixed, PREFIXED), (empty, EMPTY)] {
        for &(query, expected) in queries {
            member(&bytes, query, expected);
        }
    }
}

#[test]
fn binary_and_empty_member() {
    let bytes = fixture("", &[("data", b"\0\xff\x80", 0), ("end", b"", 0)]);
    member(&bytes, "data", Some(b"\0\xff\x80"));
    member(&bytes, "end", Some(b""));
}

#[test]
fn ignores_inactive_fields_and_used_count() {
    let mut bytes = fixture("", &[("hidden", b"", 42), ("ok", b"x", 0)]);
    bytes[516..520].fill(0);
    bytes[533..533 + 264].fill(255);
    member(&bytes, "ok", Some(b"x"));
}

#[test]
fn directory_bounds() {
    let mut bytes = fixture("", &[]);
    rejected(&bytes[..531], Error::ShortHeader);
    for count in [-1, i32::MAX, 2, 1] {
        bytes[512..516].copy_from_slice(&count.to_le_bytes());
        bytes.resize(
            532 + match count {
                2 => 280,
                1 => 279,
                _ => 0,
            },
            0,
        );
        rejected(&bytes, Error::InvalidDirectory);
    }
}

#[test]
fn extents() {
    let mut bytes = fixture("", &[("Range.txt", b"range\n", 0)]);
    for (offset, length) in [
        (0, 1u32),
        (u32::MAX, 2),
        (538, 1),
        (532, 7),
        (539, 0),
        (532, u32::MAX),
    ] {
        bytes[538 + 256..538 + 260].copy_from_slice(&offset.to_le_bytes());
        bytes[538 + 260..538 + 264].copy_from_slice(&length.to_le_bytes());
        rejected(&bytes, Error::InvalidExtent);
    }
}

#[test]
fn names() {
    let bytes = fixture("", &[("Range.txt", b"range\n", 0)]);
    for start in [0, 256, 538] {
        let mut damaged = bytes.clone();
        damaged[start..start + 256].fill(b'N');
        rejected(&damaged, Error::MissingNul);
    }
    let mut damaged = bytes;
    damaged[538] = 255;
    rejected(&damaged, Error::InvalidUtf8);
    rejected(
        &fixture(
            "",
            &[
                ("Collision.TXT", b"collision first\n", 0),
                ("collision.txt", b"collision second\n", 0),
            ],
        ),
        Error::DuplicatePath,
    );
}

// Both readers open the same files from the native test run.
#[test]
#[ignore = "requires vfs.generate_fixtures and the linked oracle from rust/compare.sh"]
fn production_fixtures() {
    let exe = PathBuf::from(std::env::var_os("SLF_ORACLE").expect("run sh rust/compare.sh"));
    let dir = PathBuf::from(std::env::var_os("SLF_FIXTURES").expect("run sh rust/compare.sh"));

    let valid = [
        ("valid.slf", 2, VALID),
        ("prefixed.slf", 1, PREFIXED),
        ("empty.slf", 0, EMPTY),
    ];
    let invalid = [
        ("short-header.slf", Error::ShortHeader),
        ("negative-count.slf", Error::InvalidDirectory),
        ("overflow-count.slf", Error::InvalidDirectory),
        ("impossible-count.slf", Error::InvalidDirectory),
        ("truncated-directory.slf", Error::InvalidDirectory),
        ("range-before-payload.slf", Error::InvalidExtent),
        ("range-past-eof.slf", Error::InvalidExtent),
        ("range-in-directory.slf", Error::InvalidExtent),
        ("range-cross-directory.slf", Error::InvalidExtent),
        ("no-nul-entry.slf", Error::MissingNul),
        ("no-nul-library-name.slf", Error::MissingNul),
        ("no-nul-library-path.slf", Error::MissingNul),
        ("case-collision.slf", Error::DuplicatePath),
    ];
    let file_count = dir
        .read_dir()
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "slf"))
        .count();
    assert_eq!(
        file_count,
        valid.len() + invalid.len(),
        "SLF fixture set changed"
    );

    for (name, error) in invalid {
        let file = dir.join(name);
        let bytes = std::fs::read(&file).unwrap();
        assert_eq!(Slf::open(&bytes).err(), Some(error), "{name}");
        check_oracle(&exe, &file, None, 2, &[]);
    }

    for (name, count, queries) in valid {
        let file = dir.join(name);
        let bytes = std::fs::read(&file).unwrap();
        let archive = Slf::open(&bytes).unwrap();
        let mut listing: Vec<_> = archive
            .entries()
            .map(|e| format!("{}\t{}\n", e.path, e.length))
            .collect();
        assert_eq!(listing.len(), count, "{name}");
        listing.sort();
        check_oracle(&exe, &file, None, 0, listing.concat().as_bytes());

        for &(query, expected) in queries {
            assert_eq!(
                archive.read(query),
                expected.ok_or(Error::NotFound),
                "{name} {query}"
            );
            match expected {
                Some(data) => check_oracle(&exe, &file, Some(query), 0, data),
                None => check_oracle(&exe, &file, Some(query), 3, &[]),
            }
        }
    }
}
