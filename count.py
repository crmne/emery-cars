"""Counts the tokens and lines of the 30 programs again and compares them with cars.csv.

It needs tiktoken: pip install tiktoken. Blank lines and lines that hold only a comment don't count.
"""
import csv
from pathlib import Path

import tiktoken

here = Path(__file__).resolve().parent
tokenizer = tiktoken.get_encoding("o200k_base")
wrong = 0
with open(here / "cars.csv", newline="") as table:
    for car in csv.DictReader(table):
        comment = "#" if car["program"].endswith((".ey", ".rb")) else "//"
        lines = [line for line in (here / car["program"]).read_text().splitlines()
                 if line.strip() and not line.lstrip().startswith(comment)]
        tokens = len(tokenizer.encode_ordinary("\n".join(lines)))
        same = (tokens, len(lines)) == (int(car["program_tokens"]), int(car["program_lines"]))
        wrong += not same
        print(f"{car['car']:8}{tokens:6} tokens{len(lines):5} lines  {'as in cars.csv' if same else 'NOT as in cars.csv'}")
raise SystemExit(wrong > 0)
