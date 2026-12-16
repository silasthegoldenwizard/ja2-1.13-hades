"""VFS-Sollwerte für dynamische E-Mail- und Truppnamenlisten."""

import hashlib
import struct

from parity_cache import require

LABELS = {"base": ("abc", 11), "mod": ("mod", 22), "archive": ("slf", 33), "user": ("usr", 44)}


def files(layer, overlay=False):
    key, sender = LABELS[layer]
    if overlay:
        data = ("<EMAILS><EMAIL><Sender>98</Sender><Subject>Ä</Subject><Message>Neu</Message>"
                "</EMAIL><EMAIL><Subject>🌍</Subject><Message/></EMAIL></EMAILS>")
        yield "TableData/Email/German.Emails.xml", data.encode()
        return
    mail = (f"<EMAILS><EMAIL><Sender>{sender}</Sender><Subject>Start-{key}</Subject>"
            f"<Message>Text-{key}</Message><Message>eins<![CDATA[ zwei]]></Message></EMAIL>"
            f"<EMAIL><Sender>{sender+1}</Sender><Subject>Brief-{key}</Subject>"
            "<Message>drei</Message></EMAIL><EMAIL><Index>7</Index><Sender>3</Sender></EMAIL></EMAILS>")
    team = (f"<SQUAD_NAMES><SQUADNAME><uiIndex>5</uiIndex><Squad>Gruppe-{key}</Squad>"
            "<Squad>Blau</Squad></SQUADNAME><SQUADNAME><uiIndex>5</uiIndex>"
            "<unknown><Squad>skip</Squad></unknown><Squad>Grün</Squad></SQUADNAME></SQUAD_NAMES>")
    yield "TableData/Email/Emails.xml", mail.encode()
    yield "TableData/SquadNames.xml", team.encode()


def expected(winner):
    key, sender = LABELS[winner]

    def word(value):
        return struct.pack("<I", value)

    def wide(value):
        return (value + "\0").encode("utf-32le")

    def text(value):
        return word(len(value)) + wide(value)

    result = bytearray()
    for localized in (False, True):
        start = (f"Start-{key}", f"Brief-{key}")
        subjects = ("Ä", "🌍") if localized else start
        messages = (("Neu", "eins zwei"), ("",)) if localized else ((f"Text-{key}", "eins zwei"), ("drei",))
        for i in range(2):
            prefix = wide(subjects[i])
            result += word(sender + i) + (prefix + wide(start[i])[len(prefix):]).ljust(512, b"\0")
            result += word(len(messages[i])) + b"".join(text(s) for s in messages[i])
        for i in range(2):
            result += word(sender + i) + word(len(messages[i])) + text(subjects[i])
    for team in (f"Gruppe-{key}", "Blau", "Grün"):
        result += text(team) + text(" " + team)
    return bytes(result)


def verify(winner, data):
    require(data == expected(winner), f"Abweichende E-Mail- oder Truppliste für {winner}")
    return hashlib.sha256(data).hexdigest()
