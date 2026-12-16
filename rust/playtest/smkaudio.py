"""SMK-Tonspuren des englischen Testprofils im anonymen RAM-Puffer."""
import struct
from collections.abc import Mapping

from parity_cache import require

from .calls import ACTION_FIELDS


_WAV_LIMIT = 16 * 1024 * 1024
_VIDEO = struct.Struct("<BIIB")
_SPUR = struct.Struct("<BBI")
_HEADER = struct.Struct("<4sI8sIHHIIHH4sI")
_WAV_AUFRUF = "ja2_platform_smk_wav"
_AUDIO_AUFRUF = "ja2_platform_smk_audio"


def _wav_daten(wav):
    """Prüft den WAV-Container und gibt nur die PCM-Metadaten zurück."""
    require(len(wav) > _HEADER.size, "WAV ohne Nutzdaten")
    riff, groesse, fmt, laenge, code, kanaele, rate, byte_rate, block, tiefe, data, pcm = _HEADER.unpack_from(wav)
    require(riff == b"RIFF" and groesse == len(wav) - 8, "Falscher RIFF-Kopf")
    require(fmt == b"WAVEfmt " and laenge == 16 and code == 1, "Falsches PCM-Format")
    require(kanaele in (1, 2) and tiefe in (8, 16) and rate > 0, "Ungültige Audioeingabe")
    require(block == kanaele * (tiefe // 8) and byte_rate == rate * block, "Falsche Blockgröße oder Byterate")
    require(data == b"data" and pcm == len(wav) - _HEADER.size and pcm % block == 0, "Falsche PCM-Länge")
    return kanaele, tiefe, rate, pcm


def read(take):
    """Liest ein Videopaket nach Tag 6, ohne Audioinhalte zurückzugeben."""
    maske, bilder, zugriffe, play = _VIDEO.unpack(take(_VIDEO.size))
    require(maske <= 127, "Ungültige Spurenmaske")
    require(maske != 0 or bilder == 0, "Frames bei leerer Spurenmaske")
    maskierte_spuren = maske.bit_count()
    require(play <= maskierte_spuren, "Zu viele Play-Aufrufe")
    require(play <= zugriffe <= bilder * play, "Ungültige Zugriffszahl")

    spuren = []
    vorher = -1
    for _ in range(play):
        nummer, gestartet, groesse = _SPUR.unpack(take(_SPUR.size))
        require(vorher < nummer < 7, "Ungültige Spurreihenfolge")
        require(maske & (1 << nummer) != 0, "Spur fehlt in der Maske")
        require(gestartet in (0, 1), "Ungültiges Startkennzeichen")
        require(44 <= groesse <= _WAV_LIMIT, "WAV-Größe außerhalb des Limits")
        kanaele, tiefe, rate, pcm = _wav_daten(take(groesse))
        spuren.append(dict(
            nummer=nummer, gestartet=gestartet, kanaele=kanaele,
            tiefe=tiefe, rate=rate, pcm=pcm,
        ))
        vorher = nummer

    return dict(maske=maske, bilder=bilder, zugriffe=zugriffe, spuren=spuren)


def decoded_track(take, videos, index):
    """Prüft die Wiedergabereihenfolge und die tatsächlich gelieferten Stereoblöcke."""
    started = [(i, s) for i, v in enumerate(videos) for s in v["spuren"] if s["gestartet"]]
    require(index < len(started), "Zusätzlicher PCM-Block")
    i, track = started[index]
    film, number, calls, size = struct.unpack("<BBII", take(10))
    require((film, number) == (i, track["nummer"]), "Falsche Reihenfolge der dekodierten Tonspuren")
    require(0 < size <= _WAV_LIMIT and size % 8 == 0, "Ungültige Stereolänge")
    frames = size // 8
    require(calls == frames // 2048 + 1, "Abweichende Zahl der Decoderaufrufe")
    # Ein voller Block fordert einen weiteren Aufruf bis zum bestätigten Ende an.
    source = track["pcm"] // (track["kanaele"] * (track["tiefe"] // 8))
    expected = (source * 48000 + track["rate"] - 1) // track["rate"]
    require(frames == expected, f"Abweichende Zahl dekodierter Stereopaare {frames} statt {expected}")
    require(len(take(size)) == size, "Dekodierte Tonspur abgeschnitten")
    return dict(film=film, spur=number, abrufe=calls, paare=frames, bytes=size)


def check_profile(videos, *, cold, sound, natural=False):
    """Prüft die echten Videos im englischen Profil unabhängig vom Backend."""
    erwartet = [(486, 456, 2_857_328), (187, 172, 2_198_828)]
    if natural:
        erwartet.insert(1, (109, 94, 1_281_548))
    if cold:
        erwartet.pop()
    require(len(videos) == len(erwartet), "Falsche Anzahl der SMK-Videos")
    for video, (bilder, zugriffe, pcm) in zip(videos, erwartet):
        spur = dict(nummer=0, gestartet=int(sound), kanaele=2, tiefe=16, rate=44100, pcm=pcm)
        require(video == dict(maske=1, bilder=bilder, zugriffe=zugriffe, spuren=[spur]),
                "Abweichende Tonspur im englischen Intro")


def _pruefe_zaehler(counts, name, erwartet):
    ist = counts.get(name)
    require(isinstance(ist, Mapping), f"Aufrufzähler für {name} fehlt")
    require(ist.keys() == erwartet.keys(), f"Falsche Zählerfelder für {name}")
    for feld, soll in erwartet.items():
        wert = ist[feld]
        require(type(wert) is int and wert == soll, f"Falscher Zähler für {name}.{feld}")


def check_calls(counts, videos):
    """Vergleicht die Aufrufzähler mit den bereits geprüften Videopaketen."""
    audio = dict.fromkeys(ACTION_FIELDS[_AUDIO_AUFRUF], 0)
    for video in videos:
        play = len(video["spuren"])  # Auch ein fehlgeschlagener Start zählt als Aufruf.
        audio["info"] += 1
        audio["pruefen"] += 7
        audio["spielen"] += play
        audio["ende"] += 2
        if video["maske"]:
            maskierte_spuren = video["maske"].bit_count()
            audio["aktivieren"] += 1
            audio["reservieren"] += maskierte_spuren
            audio["erstes"] += 1
            audio["weiter"] += video["bilder"]
            audio["groesse"] += video["bilder"] * maskierte_spuren
            audio["lesen"] += video["zugriffe"]
            audio["abschluss"] += 7
            audio["leeren"] += 7 - play
            audio["schreiben"] += play

    _pruefe_zaehler(counts, _WAV_AUFRUF, {
        "aufrufe": audio["spielen"], "status_abweichend": 0,
    })
    audio["aufrufe"] = sum(audio.values())
    audio["status_abweichend"] = 0
    _pruefe_zaehler(counts, _AUDIO_AUFRUF, audio)
