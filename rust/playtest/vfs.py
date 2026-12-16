"""Private Profile mit losen Dateien und synthetischen SLF-Archiven."""

import struct


def archive(name, files):
    header = struct.pack("<256s256siiHHB7x", name, b"", len(files), len(files), 0, 0x0200, 1)
    data = bytearray(header)
    entries = bytearray()
    for path, content in files:
        entries += struct.pack("<256sII16x", path.replace("/", "\\").encode(), len(data), len(content))
        data += content
    return bytes(data + entries)


def layered_files(root, order, mod, packed, library, label):
    profile, assets = root / "profile", root / "assets"
    for subdir in ("Maps/Temp", "Temp", "ShadeTables"):
        (profile / subdir).mkdir(parents=True)
    for name, data in mod:
        destination = assets / "mod" / name
        destination.parent.mkdir(parents=True, exist_ok=True)
        destination.write_bytes(data)
    (assets / f"{library}.slf").write_bytes(archive(label, list(packed)))
    ini = (f"[vfs_config]\nPROFILES = {','.join(order)},user\n"
           "[PROFILE_user]\nNAME = user\nWRITE = true\n[LOC_files]\nTYPE = DIRECTORY\nPATH = \n"
           f"[PROFILE_mod]\nNAME = mod\nPROFILE_ROOT = {assets / 'mod'}\nLOCATIONS = files\n"
           f"[PROFILE_archive]\nNAME = archive\nPROFILE_ROOT = {assets}\nLOCATIONS = {library}\n"
           f"[LOC_{library}]\nTYPE = LIBRARY\nPATH = {library}.slf\nVFS_PATH = {library}.slf\nMOUNT_POINT = \n")
    (profile / "vfs_config.ini").write_text(ini)
    return ["--profile", profile, "--settings", profile, "--temp", profile / "Maps/Temp", "--assets", assets]
