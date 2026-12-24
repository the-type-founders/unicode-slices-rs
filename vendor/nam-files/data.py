# /// script
# requires-python = ">=3.9"
# ///

import json
import os
import re
import sys

ROOT = os.path.dirname(os.path.abspath(__file__))

# The languages by the names of their files. The codes are as in the Unicode
# Common Locale Data Repository, where the script is implied when it is the most
# likely one. The scripts are those that the Unicode Character Database assigns
# codepoints to, and hence the ones that a language is written in are given
# individually: Japanese in Han, Hiragana, and Katakana rather than in Jpan.
LANGUAGES = {
    "hongkong-chinese": ("zh-Hant-HK", "Hong Kong Chinese", ["Hani"]),
    "japanese": ("ja", "Japanese", ["Hani", "Hira", "Kana"]),
    "korean": ("ko", "Korean", ["Hang", "Hani"]),
    "simplified-chinese": ("zh", "Simplified Chinese", ["Hani"]),
    "traditional-chinese": ("zh-Hant", "Traditional Chinese", ["Hani"]),
}

SUMMARY = re.compile(r"# (\d+) codepoints in (\d+) subsets\.")
CODEPOINT = re.compile(r"codepoints: (\d+)(?: #.*)?")


def read(name):
    path = os.path.join(ROOT, "source", "slices", f"{name}_default.txt")
    with open(path, encoding="utf-8") as file:
        return file.read()


def parse(value):
    summary = None
    slices = []
    slice = None
    for line in map(str.strip, value.splitlines()):
        if match := SUMMARY.fullmatch(line):
            summary = (int(match[1]), int(match[2]))
        elif not line or line.startswith("#"):
            continue
        elif line == "subsets {" and slice is None:
            slice = set()
        elif line == "}" and slice is not None:
            slices.append(slice)
            slice = None
        elif (match := CODEPOINT.fullmatch(line)) and slice is not None:
            slice.add(int(match[1]))
        else:
            raise ValueError(f"found an unsupported construct: {line}")
    if slice is not None:
        raise ValueError("found an unterminated subset")
    # A codepoint belongs to one slice only.
    count = len(set().union(*slices))
    if count != sum(map(len, slices)):
        raise ValueError("found a codepoint in more than one subset")
    if summary != (count, len(slices)):
        raise ValueError(f"expected {summary}, found {(count, len(slices))}")
    # The subsets are listed from the lowest to the highest priority.
    slices.reverse()
    return slices


def merge(codepoints):
    ranges = []
    for codepoint in sorted(codepoints):
        # The upper bound is exclusive.
        if ranges and ranges[-1][1] == codepoint:
            ranges[-1][1] = codepoint + 1
        else:
            ranges.append([codepoint, codepoint + 1])
    return ranges


def write(language):
    # A slice takes a line, which keeps the file from having a line for each bound.
    slices = ",\n".join(
        "        " + json.dumps(slice, separators=(",", ":"))
        for slice in language["slices"]
    )
    fields = ",\n".join(
        f"      {json.dumps(key)}: {json.dumps(value)}"
        for key, value in language.items()
        if key != "slices"
    )
    return f'    {{\n{fields},\n      "slices": [\n{slices}\n      ]\n    }}'


languages = []
for name, (code, title, scripts) in LANGUAGES.items():
    languages.append(
        {
            "code": code,
            "name": title,
            "scripts": scripts,
            "slices": list(map(merge, parse(read(name)))),
        }
    )
languages.sort(key=lambda language: language["code"])
sys.stdout.write('{\n  "languages": [\n')
sys.stdout.write(",\n".join(map(write, languages)))
sys.stdout.write("\n  ]\n}\n")
