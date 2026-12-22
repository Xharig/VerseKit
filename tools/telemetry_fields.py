#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-only
"""The field numbers of the telemetry of the game, read from the descriptor inside `StarCitizen.exe`.

Writes `crates/versekit-core/src/telemetry/fields.json` (message and field names, numbers and types only), which a test
holds the catalogue against. Run it after every patch: `--check` reports what the game moved, added or dropped.

Usage: py -I tools/telemetry_fields.py [path to StarCitizen.exe] [--check]
"""
import json
import mmap
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TARGET = ROOT / "crates" / "versekit-core" / "src" / "telemetry" / "fields.json"
FILES = ["sc/game/telemetry/v1/types.proto", "sc/game/telemetry/v1/api.proto"]
EXE = Path(r"C:\Program Files\Roberts Space Industries\StarCitizen\LIVE\Bin64\StarCitizen.exe")
# The scalar types of a descriptor by their number; 11 is a message and 14 an enum, named by the field itself.
SCALARS = {1: "double", 2: "float", 3: "int64", 4: "uint64", 5: "int32", 8: "bool", 9: "string", 13: "uint32"}


def varint(data, at):
    value = shift = 0
    while True:
        byte = data[at]
        at += 1
        value |= (byte & 0x7F) << shift
        if byte < 0x80:
            return value, at
        shift += 7


def fields(data):
    """(number, value) of every field of a protobuf message."""
    at = 0
    while at < len(data):
        tag, at = varint(data, at)
        if tag & 7 == 0:
            value, at = varint(data, at)
        elif tag & 7 == 2:
            size, at = varint(data, at)
            value, at = data[at:at + size], at + size
        else:
            raise ValueError(f"wire type {tag & 7}")
        yield tag >> 3, value


def one(data, number, default=None):
    return next((v for n, v in fields(data) if n == number), default)


def descriptor(memory, name):
    """The FileDescriptorProto of `name`: it starts with field 1, the name, and ends where no field of it follows."""
    start = memory.find(b"\x0a" + bytes([len(name)]) + name.encode())
    if start < 0:
        raise SystemExit(f"{name}: not in the program")
    at = start
    while True:
        tag, after = varint(memory, at)
        number = tag >> 3
        if number == 1 and at != start:
            break
        if tag & 7 == 2 and number in (1, 2, 3, 4, 5, 6, 7, 8, 9):
            size, after = varint(memory, after)
            at = after + size
        elif tag == (12 << 3 | 2):
            size, after = varint(memory, after)
            at = after + size
        else:
            break
    return bytes(memory[start:at])


def take_message(data, prefix, messages, enums):
    name = prefix + one(data, 1, b"").decode()
    found = {}
    for number, value in fields(data):
        if number == 2:
            field = dict(fields(value))
            # A named type stands as `.sc.game.telemetry.v1.VehicleDoorState.DoorOpenState`.
            kind = SCALARS.get(field[5]) or field[6].decode().removeprefix(".sc.game.telemetry.v1.")
            if field.get(4) == 3:
                kind = "repeated " + kind
            found[str(field[3])] = [field[1].decode(), kind]
        elif number == 3:
            take_message(value, name + ".", messages, enums)
        elif number == 4:
            take_enum(value, name + ".", enums)
    messages[name] = found


def take_enum(data, prefix, enums):
    name = prefix + one(data, 1, b"").decode()
    values = {}
    for number, value in fields(data):
        if number == 2:
            values[str(one(value, 2, 0))] = one(value, 1, b"").decode()
    enums[name] = values


def read(path):
    messages, enums = {}, {}
    with open(path, "rb") as f, mmap.mmap(f.fileno(), 0, access=mmap.ACCESS_READ) as memory:
        for file in FILES:
            for number, value in fields(descriptor(memory, file)):
                if number == 4:
                    take_message(value, "", messages, enums)
                elif number == 5:
                    take_enum(value, "", enums)
    return {"messages": messages, "enums": enums}


def main():
    args = [a for a in sys.argv[1:] if a != "--check"]
    exe = Path(args[0]) if args else EXE
    found = read(exe)
    if "--check" not in sys.argv:
        TARGET.write_text(json.dumps(found, indent=1, sort_keys=True) + "\n", encoding="utf-8", newline="\n")
        print(f"written: {len(found['messages'])} messages, {len(found['enums'])} enums")
        return
    kept = json.loads(TARGET.read_text(encoding="utf-8"))
    differences = []
    for section in ("messages", "enums"):
        for name in sorted(set(kept[section]) | set(found[section])):
            old, new = kept[section].get(name, {}), found[section].get(name, {})
            for number in sorted(set(old) | set(new), key=int):
                if old.get(number) != new.get(number):
                    differences.append(f"{name} {number}: {old.get(number)} -> {new.get(number)}")
    print("\n".join(differences) or "the same")
    raise SystemExit(1 if differences else 0)


if __name__ == "__main__":
    main()
