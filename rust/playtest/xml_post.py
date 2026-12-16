import hashlib
from parity_cache import require

FACE_RECORD = 8
ARCHIVE_FACE_ID = 1 + (160 + 160 + 1120) * 4
ARCHIVE_RECORD = ARCHIVE_FACE_ID + 3
FACES_SIZE = 200 * FACE_RECORD
ARCHIVE_SIZE = 255 * ARCHIVE_RECORD
SNAPSHOT_SIZE = FACES_SIZE + ARCHIVE_SIZE
DATA_SIZE = 2 * SNAPSHOT_SIZE


def check_archive_mod(archive, positions):
    require(positions == [*range(2, 185, 7), 254], "Die XML-Mod für das A.I.M.-Archiv fehlt oder wurde überlagert")
    for number, slot in enumerate(positions):
        row = archive[slot * ARCHIVE_RECORD:(slot + 1) * ARCHIVE_RECORD]
        require(row[0] == slot and int.from_bytes(row[-3:-1], "little") == number, "Falsche Archivkennung")
        for offset, prefix in ((1, "Test"), (641, "Archiv "), (1281, "Prüfung ")):
            expected = f"{prefix}{number:02}\0".encode("utf-32le")
            require(row[offset:offset + len(expected)] == expected, "Falscher Text im modifizierten Archiv")


def verify(data: bytes, reference: bytes | None, *, archive_mod=False) -> dict:
    require(len(data) == DATA_SIZE, "Falsche Datenlänge")
    if reference is not None:
        require(len(reference) == DATA_SIZE, "Falsche Referenzlänge")
        require(data == reference, "Referenz stimmt nicht überein")

    original = memoryview(data)
    faces = bytearray(original[:FACES_SIZE])
    archive = original[FACES_SIZE:SNAPSHOT_SIZE]
    expected_archive = bytearray(archive)

    face_changes = 0
    for i in range(200):
        start = i * FACE_RECORD
        index = start + 4
        if (i == 0 and not any(faces[:FACE_RECORD])) or (
            i != 0 and faces[index:index + 2] == b"\x00\x00"
        ):
            faces[index:index + 2] = b"\xff\xff"
            face_changes += 1

    plan = [255] * 255
    kept = 0
    for source in range(255):
        field = source * ARCHIVE_RECORD + ARCHIVE_FACE_ID
        if archive[field:field + 2] != b"\xff\xff":
            plan[kept] = source
            kept += 1

    if archive_mod:
        check_archive_mod(archive, plan[:kept])
    for dest in range(kept):
        src_start = plan[dest] * ARCHIVE_RECORD
        dst_start = dest * ARCHIVE_RECORD
        expected_archive[dst_start:dst_start + ARCHIVE_RECORD] = (
            archive[src_start:src_start + ARCHIVE_RECORD]
        )

    resets = 0
    for dest in range(254, kept - 1, -1):
        field = dest * ARCHIVE_RECORD + ARCHIVE_FACE_ID
        resets += expected_archive[field:field + 2] != b"\xff\xff"
        expected_archive[field:field + 2] = b"\xff\xff"

    final_faces_end = SNAPSHOT_SIZE + FACES_SIZE
    require(original[SNAPSHOT_SIZE:final_faces_end] == faces,
            "Gesichtsdaten stimmen nicht überein")
    require(original[final_faces_end:] == expected_archive,
            "Archivdaten stimmen nicht überein")
    return {
        "sha256": hashlib.sha256(data).hexdigest(),
        "portraetbytes": FACES_SIZE, "archivbytes": ARCHIVE_SIZE,
        "gesamtlaenge": len(data),
        "belegt": kept,
        "zurueckgesetzt": resets,
        "verschoben": sum(i != src for i, src in enumerate(plan[:kept])),
        "gesichtsindizes_geaendert": face_changes,
    }
