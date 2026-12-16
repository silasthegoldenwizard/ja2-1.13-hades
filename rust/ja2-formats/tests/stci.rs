use ja2_formats::stci::{
    decode_header, decode_subimages, Error, Format, Header, Sections, Subimage, HEADER_SIZE,
};
use std::fmt::Write;
use std::path::Path;
use std::process::Command;

// An independent 3x2 RGB32 header with alpha, nonzero padding and an app tail.
fn rgba() -> [u8; HEADER_SIZE] {
    let mut h = [0; HEADER_SIZE];
    h[..4].copy_from_slice(b"STCI");
    h[4] = 24;
    h[8] = 24;
    h[12..16].copy_from_slice(&[0x78, 0x56, 0x34, 0x12]);
    h[16] = 7; // RGB, alpha, transparency
    h[20] = 2;
    h[22] = 3;
    h[26] = 255;
    h[29] = 255;
    h[32] = 255;
    h[39] = 255;
    h[40..44].copy_from_slice(&[8, 8, 8, 8]);
    h[44] = 32;
    h[45..48].fill(0xff);
    h[48] = 2;
    h
}

const BAD_RGB: &[(usize, u8, Error)] = &[
    (0, 0, Error::BadMagic),
    (16, 4 | 32, Error::InvalidFlags),
    (20, 0, Error::InvalidDimensions),
    (44, 8, Error::InvalidDepth),
    (26, 0, Error::InvalidMasks),
    (28, 1, Error::InvalidMasks),
    (36, 1, Error::InvalidMasks),
    (44, 24, Error::InvalidMasks),
    (8, 0, Error::InvalidSize),
    (8, 23, Error::InvalidSize),
];

#[test]
fn aligned_header_and_section_limits() {
    let h = rgba();
    let header = decode_header(&h, 90).unwrap();
    assert_eq!(header.transparent_value, 0x12345678);
    assert_eq!((header.width, header.height, header.depth), (3, 2, 32));
    assert_eq!(header.app_data_size, 2);
    assert_eq!(
        header.format,
        Format::Rgb {
            masks: [0xff0000, 0xff00, 0xff, 0xff000000],
            depths: [8; 4],
        }
    );
    assert_eq!(
        header.sections,
        Sections {
            palette: 64,
            subimages: 64,
            pixels: 64,
            app: 88
        }
    );
    for len in 0..64 {
        assert_eq!(decode_header(&h[..len], 90), Err(Error::ShortHeader));
    }
    for size in 0..90 {
        assert_eq!(decode_header(&h, size), Err(Error::SectionBounds));
    }
    assert_eq!(decode_header(&h, 100), Ok(header));
}

#[test]
fn rgb_constraints_and_overflows() {
    let mut h = rgba();
    h[40] = 1; // Per-channel annotations are advisory.
    assert!(decode_header(&h, 90).is_ok());
    for &(offset, value, ref error) in BAD_RGB {
        let mut bad = h;
        bad[offset] = value;
        assert_eq!(
            &decode_header(&bad, 90).unwrap_err(),
            error,
            "byte {offset}"
        );
    }
    let max = u32::MAX as usize;
    h[20..24].fill(255);
    assert_eq!(decode_header(&h, max), Err(Error::InvalidSize));
    let mut bad = rgba();
    bad[48..52].fill(255);
    assert_eq!(decode_header(&bad, max), Err(Error::SectionBounds));
    #[cfg(target_pointer_width = "64")]
    assert_eq!(decode_header(&rgba(), max + 1), Err(Error::SectionBounds));
}

#[test]
fn indexed_canvas_and_table() {
    let mut h = [0; HEADER_SIZE];
    h[..4].copy_from_slice(b"STCI");
    h[8] = 1;
    h[16] = 8 | 32;
    h[25] = 1; // 256 colours
    h[28] = 2;
    h[30..33].fill(8);
    h[44] = 8;
    let header = decode_header(&h, 865).unwrap();
    assert_eq!(
        header.format,
        Format::Indexed {
            colours: 256,
            subimages: 2,
            depths: [8; 3]
        }
    );
    assert_eq!(
        header.sections,
        Sections {
            palette: 64,
            subimages: 832,
            pixels: 864,
            app: 865
        }
    );
    for size in [831, 863, 864] {
        assert_eq!(decode_header(&h, size), Err(Error::SectionBounds));
    }
    for (offset, value, error) in [
        (16, 8 | 32 | 16, Error::InvalidFlags),
        (25, 0, Error::InvalidPalette),
        (28, 0, Error::InvalidSubimages),
        (44, 16, Error::InvalidDepth),
    ] {
        let mut bad = h;
        bad[offset] = value;
        assert_eq!(decode_header(&bad, 865), Err(error));
    }
    h[8..12].fill(255);
    assert_eq!(
        decode_header(&h, u32::MAX as usize),
        Err(Error::SectionBounds)
    );
    h[16] = 8;
    h[20] = 1;
    h[22] = 1;
    assert_eq!(decode_header(&h, 865), Err(Error::InvalidSubimages));
}

// The first line is emitted directly from the native STCIHeader and STCISections.
// The last line comes from the resulting image_type on a successful full load.
fn header_line(h: &Header) -> String {
    let s = &h.sections;
    let format = match h.format {
        Format::Indexed {
            colours,
            subimages,
            depths: [r, g, b],
        } => format!("indexed {colours} {subimages} {r} {g} {b}"),
        Format::Rgb {
            masks: [r, g, b, a],
            depths: [rd, gd, bd, ad],
        } => format!("rgb {r} {g} {b} {a} {rd} {gd} {bd} {ad}"),
    };
    format!(
        "{} {} {} {} {} {} {} {} {} {} {} {} {format}",
        h.original_size,
        h.stored_size,
        h.transparent_value,
        h.flags,
        h.width,
        h.height,
        h.depth,
        h.app_data_size,
        s.palette,
        s.subimages,
        s.pixels,
        s.app
    )
}

fn loaded_line(h: &Header) -> String {
    let count = match h.format {
        Format::Indexed { subimages, .. } => subimages,
        Format::Rgb { .. } => 0,
    };
    format!(
        "loaded {} {} {} {} {} {count}",
        h.width, h.height, h.depth, h.stored_size, h.app_data_size
    )
}

// Empty cells are transparent, including next to a literal palette index zero.
fn check_grid(dir: &Path, prefix: &str, frame: &Subimage<'_>) {
    let mask = std::fs::read(dir.join(format!("{prefix}.mask"))).unwrap();
    let indices = std::fs::read(dir.join(format!("{prefix}.indices"))).unwrap();
    let width = usize::from(frame.width);
    assert_eq!(mask.len(), width * usize::from(frame.height));
    assert_eq!(indices.len(), mask.len());
    let mut grid = vec![None; mask.len()];
    frame
        .visit_literals(|row, col, run| {
            let start = usize::from(row) * width + usize::from(col);
            for (i, &index) in run.iter().enumerate() {
                grid[start + i] = Some(index);
            }
        })
        .unwrap();
    for (i, pixel) in grid.iter().enumerate() {
        assert_eq!(
            *pixel,
            (mask[i] != 0).then_some(indices[i]),
            "{prefix} pixel {i}"
        );
    }
}

fn frame_lines(dir: &Path, name: &str, bytes: &[u8], loads: bool) -> String {
    let result = decode_subimages(bytes);
    assert_eq!(result.is_ok(), loads, "{name}: {result:?}");
    let frames = match result {
        Ok(frames) => frames,
        Err(error) => {
            // Compare the actual P710 rejection reason, not just load failure.
            let reason = match error {
                Error::SubimageBounds => "subimage span outside pixel section",
                Error::RunOverflow => "run exceeds declared width",
                Error::RowUnderflow => "row underfills declared width",
                Error::TruncatedLiteral => "literal exceeds subimage span",
                Error::MissingTerminator => "row missing terminator",
                other => panic!("unexpected error in {name}: {other:?}"),
            };
            return format!("invalid ETRLE {reason}.\n");
        }
    };
    let mut lines = String::new();
    for (i, frame) in frames.iter().enumerate() {
        writeln!(
            lines,
            "frame {} {} {} {} {} {}",
            frame.data_offset,
            frame.data.len(),
            frame.offset_x,
            frame.offset_y,
            frame.width,
            frame.height
        )
        .unwrap();
        frame
            .visit_literals(|row, column, indices| {
                write!(lines, "run {row} {column}").unwrap();
                for index in indices {
                    write!(lines, " {index}").unwrap();
                }
                lines.push('\n');
            })
            .unwrap();
        if dir.ends_with("images") {
            match (name, i) {
                ("sprite.sti" | "sprite_canvas.sti" | "sprite_trailing.sti", _) => {
                    check_grid(dir, &format!("sprite_frame{i}"), frame)
                }
                ("long_runs.sti", 0) => check_grid(dir, "long_runs_frame0", frame),
                ("blank_frames.sti", 1) => check_grid(dir, "sprite_frame0", frame),
                ("blank_frames.sti", 4) => check_grid(dir, "sprite_frame1", frame),
                _ => {}
            }
        }
    }
    lines
}

fn compare(exe: &Path, dir: &Path, name: &str, valid_header: bool, loads: bool) {
    let bytes = std::fs::read(dir.join(name)).unwrap();
    let header = decode_header(&bytes, bytes.len());
    assert_eq!(header.is_ok(), valid_header, "{name}: {header:?}");
    let metadata = header
        .as_ref()
        .map(header_line)
        .unwrap_or_else(|_| "invalid".into());
    let frames = match &header {
        Ok(Header {
            format: Format::Indexed { subimages, .. },
            ..
        }) if *subimages != 0 => frame_lines(dir, name, &bytes, loads),
        _ => String::new(),
    };
    let image = if loads {
        loaded_line(header.as_ref().unwrap())
    } else {
        "rejected".into()
    };
    let result = Command::new(exe).arg(dir).arg(name).output().unwrap();
    assert!(result.status.success(), "{name}: {result:?}");
    assert_eq!(
        String::from_utf8(result.stdout).unwrap(),
        format!("{metadata}\n{frames}{image}\n"),
        "{name}"
    );
}

#[test]
#[ignore = "requires the stci.header_parity CTest build and generated fixtures"]
fn native_fixtures() {
    let exe = std::env::var_os("STCI_ORACLE").unwrap();
    let exe = Path::new(&exe);
    let root = std::env::var_os("STCI_FIXTURES").unwrap();
    let root = Path::new(&root);
    // The full loader rejects these only after ValidateHeader succeeds.
    let payload_errors = [
        "bad_deflate_checksum.sti",
        "bad_deflate_header.sti",
        "bad_deflate_truncated.sti",
        "bad_empty_object_length.sti",
        "bad_empty_object_offset.sti",
        "bad_object_length.sti",
        "bad_object_offset.sti",
        "bad_literal_overflow.sti",
        "bad_literal_truncated.sti",
        "bad_missing_eol.sti",
        "bad_run_overflow.sti",
        "bad_run_underflow.sti",
    ];
    for (folder, expected) in [("images", (41, 25, 13)), ("resources", (6, 6, 6))] {
        let dir = root.join(folder);
        let mut counts = (0, 0, 0);
        let mut surface_spans = 0;
        for entry in dir.read_dir().unwrap() {
            let name = entry.unwrap().file_name().into_string().unwrap();
            if !name.ends_with(".sti") {
                continue;
            }
            let loads = !name.starts_with("bad_");
            let valid = loads || payload_errors.contains(&name.as_str());
            compare(exe, &dir, &name, valid, loads);
            // The original M3 generator predates the two single-frame surface cases.
            if folder == "images" && matches!(name.as_str(), "span_exact.sti" | "span_extra.sti") {
                surface_spans += 1;
                continue;
            }
            counts.0 += 1;
            counts.1 += i32::from(valid);
            counts.2 += i32::from(loads);
        }
        assert!(
            matches!(surface_spans, 0 | 2),
            "incomplete surface frame pair"
        );
        assert_eq!(counts, expected, "{folder}");
    }

    // Reuse the standalone RGB cases with real files and the native FileMan.
    let dir = root.join(format!("stci-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let check = |bytes: &[u8], valid| {
        std::fs::write(dir.join("rgba.sti"), bytes).unwrap();
        compare(exe, &dir, "rgba.sti", valid, valid);
    };
    let mut image = rgba().to_vec();
    image.resize(90, 0);
    for len in 0..HEADER_SIZE {
        check(&image[..len], false);
    }
    check(&image, true);
    for &(offset, value, _) in BAD_RGB {
        let mut bad = image.clone();
        bad[offset] = value;
        check(&bad, false);
    }
    // Reverse order, a shared span, unused bytes and a sum of spans that
    // differs from the stored size. Each descriptor is independently valid.
    let mut shared = collection(1, 1, &[99, 1, 0, 0, 99, 1, 255, 0, 99, 99]);
    shared[28] = 3;
    shared[832..836].copy_from_slice(&5u32.to_le_bytes());
    shared[836..840].copy_from_slice(&3u32.to_le_bytes());
    let mut other = shared[832..848].to_vec();
    other[..4].copy_from_slice(&1u32.to_le_bytes());
    shared.splice(848..848, other.repeat(2));
    std::fs::write(dir.join("shared.sti"), shared).unwrap();
    compare(exe, &dir, "shared.sti", true, true);
    std::fs::remove_file(dir.join("shared.sti")).unwrap();

    // Test both ends of a 127-pixel row and cuts in its last literal and EOL.
    let pixels = all_controls();
    for (width, cut) in [(127, 0), (126, 0), (128, 0), (127, 1), (127, 2)] {
        let bytes = collection(width, 128, &pixels[..pixels.len() - cut]);
        std::fs::write(dir.join("controls.sti"), bytes).unwrap();
        compare(exe, &dir, "controls.sti", true, width == 127 && cut == 0);
    }
    std::fs::remove_file(dir.join("controls.sti")).unwrap();
    std::fs::remove_file(dir.join("rgba.sti")).unwrap();
    std::fs::remove_dir(dir).unwrap();
}

// One descriptor, with an app tail that must never extend the encoded span.
fn collection(width: u16, height: u16, pixels: &[u8]) -> Vec<u8> {
    let mut file = vec![0; 848];
    file[..4].copy_from_slice(b"STCI");
    file[8..12].copy_from_slice(&(pixels.len() as u32).to_le_bytes());
    file[16] = 8 | 32;
    file[25] = 1;
    file[28] = 1;
    file[44] = 8;
    file[48] = 2;
    file[836..840].copy_from_slice(&(pixels.len() as u32).to_le_bytes());
    file[840..842].copy_from_slice(&i16::MIN.to_le_bytes());
    file[842..844].copy_from_slice(&i16::MAX.to_le_bytes());
    file[844..846].copy_from_slice(&height.to_le_bytes());
    file[846..848].copy_from_slice(&width.to_le_bytes());
    file.extend_from_slice(pixels);
    file.extend_from_slice(&[0, 0]);
    file
}

// Each row starts with a transparent run of length 127 down to 0.
// The remaining pixels use literal lengths 1 through 127, starting at index 0.
fn all_controls() -> Vec<u8> {
    let mut pixels = Vec::new();
    for count in 0..=127 {
        pixels.push(0x80 | (127 - count));
        if count != 0 {
            pixels.push(count);
            pixels.extend(0..count);
        }
        pixels.push(0);
    }
    pixels
}

#[test]
fn all_etrle_control_bytes() {
    let file = collection(127, 128, &all_controls());
    let frames = decode_subimages(&file).unwrap();
    let mut next = 1;
    frames[0]
        .visit_literals(|row, column, indices| {
            assert_eq!(row, next);
            assert_eq!(column, 127 - row);
            assert!(indices.iter().copied().eq(0..row as u8));
            next += 1;
        })
        .unwrap();
    assert_eq!(next, 128);
}

#[test]
fn subimage_bounds_before_blank_frame_handling() {
    for (width, height) in [(0, 0), (0, 3), (4, 0), (1, 1)] {
        let mut bytes = collection(width, height, &[0x81, 0]);
        for (start, length) in [(3u32, 0u32), (0, 3), (2, 1), (1, u32::MAX), (u32::MAX, 2)] {
            bytes[832..836].copy_from_slice(&start.to_le_bytes());
            bytes[836..840].copy_from_slice(&length.to_le_bytes());
            assert_eq!(decode_subimages(&bytes), Err(Error::SubimageBounds));
        }
        if width == 0 || height == 0 {
            bytes[832..836].copy_from_slice(&2u32.to_le_bytes());
            bytes[836..840].fill(0);
            let frames = decode_subimages(&bytes).unwrap();
            assert_eq!(frames.len(), 1);
            let f = &frames[0];
            assert_eq!((f.width, f.height), (width, height));
            assert_eq!((f.offset_x, f.offset_y), (i16::MIN, i16::MAX));
            assert!(f.data.is_empty());
        }
    }
}

#[test]
fn etrle_row_errors() {
    for (stream, error) in [
        (&[0x84, 0][..], Error::RunOverflow),
        (&[0x82, 0], Error::RowUnderflow),
        (&[4, 1, 2, 3, 4, 0], Error::RunOverflow),
        (&[3, 1, 2], Error::TruncatedLiteral),
        (&[3, 1, 2, 3], Error::MissingTerminator),
    ] {
        assert_eq!(decode_subimages(&collection(3, 1, stream)), Err(error));
    }
    // A row must end within its own span, even if a zero follows it in the file.
    let mut image = collection(3, 1, &[0x83, 0]);
    image[836] = 1;
    assert_eq!(decode_subimages(&image), Err(Error::MissingTerminator));
    assert_eq!(
        decode_subimages(&collection(3, 2, &[0x83, 0])),
        Err(Error::MissingTerminator)
    );
}

#[test]
fn transparent_gaps_and_opaque_zero() {
    let bytes = collection(3, 2, &[0x80, 0x81, 2, 0, 255, 0, 0x83, 0, 0xa5]);
    let frames = decode_subimages(&bytes).unwrap();
    let mut grid = [[None; 3]; 2];
    frames[0]
        .visit_literals(|row, col, indices| {
            for (i, &index) in indices.iter().enumerate() {
                grid[row as usize][col as usize + i] = Some(index);
            }
        })
        .unwrap();
    assert_eq!(grid, [[None, Some(0), Some(255)], [None; 3]]);
}
