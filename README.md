# 30 voxel sports cars

30 AI agents got the same brief: write a program that draws a red sports car out of voxels. Six of them used each language. The Emery programs came out fastest, with the fewest tokens and the fewest lines.

https://github.com/user-attachments/assets/ac2bfb10-c93b-4499-b46d-287134b453c5

*Emery, Rust and Ruby build their cars, first in real time, then 100 times slower.*

![Six cars each in Emery, Rust, Rattle, Blood and Ruby](cars.png)

[Emery](https://emery-lang.org) looks like Ruby and compiles to Rust. It isn't released yet, so this repository also has the Rust that it made from the six Emery programs. You can check them with Rust alone.

## Results

Each column shows the median of six cars.

| | Emery | Rust | Rattle | Blood | Ruby |
| --- | ---: | ---: | ---: | ---: | ---: |
| Tokens the agent wrote in total | 5,375 | 5,723 | 5,784 | 6,481 | 6,514 |
| Tokens in the finished program | 2,887 | 3,873 | 3,734 | 3,740 | 3,211 |
| Lines in the finished program | 204 | 378 | 335 | 227 | 253 |
| Time of the whole program | 3.97 ms | 7.40 ms | 6.94 ms | 5.26 ms | 141.91 ms |

- **In total** is everything the agent wrote: the program, corrections, commands, messages and thinking.
- **The finished program** is counted without blank lines and lines with only a comment, and its tokens with [tiktoken](https://github.com/openai/tiktoken) and `o200k_base`.
- **The time** goes from the start of a program to its end, on a laptop with an AMD Ryzen AI 9 HX 370 and no other job running. We timed all 30 programs twice on December 27, and the five languages came in the same order both times. The table has the second session.

[cars.csv](cars.csv) has every number for every car, with the tokens that each agent read and its failed builds.

## Why is Emery faster than Rust?

It isn't: the same code runs at the same speed in both. The agents wrote better code in Emery. Its skill starts from whole numbers, and five of its six programs use decimal numbers almost only for the wheels. All six Rust programs calculate the whole car in them. That's 28 million instructions against 60 million.

## Check it

You need Ruby 3.2 or newer and [Rust](https://rustup.rs) 1.94 or newer. For all 30 cars, put `rattle` and `blood` on your path too. The script skips Rattle or Blood if its compiler is missing.

```sh
ruby bench.rb
```

It builds the programs, checks that each one still draws the same car, and times them in turns. After all 30 have run, `ruby draw.rb` draws the picture above. `python3 count.py` counts the tokens and lines again.

You can't check the tokens in total, the thinking, the tokens read, and the numbers of checks and failed builds. They come from the logs of the agents. I don't publish those, because they are full of paths and settings of my computer.

## How it was done

Each agent was GPT-6.3 Astra at medium effort in Codex 0.180.0. The Emery, Rust and Ruby agents ran on December 26, 2026. Rattle and Blood followed on December 27. The first 18 also loaded my general instructions for coding agents, which are about my computers. Each started in a folder of its own with this command.

```sh
codex exec -m gpt-6.3-astra --effort medium --web-search disabled --no-subagents --no-read-memories \
  --ignore-user-config -s workspace-write --skip-git-repo-check --json "$(cat TASK.txt)"
```

- [agents/TASK.txt](agents/TASK.txt) is the brief. `LANGUAGE` and `NAME` stood for the language and the file. `HELP` was "Rust 1.101.0 is installed." or "Ruby 4.0.10 is installed." For Emery it was "Emery looks like Ruby and compiles to Rust. The `emery` command is installed, and its guide is the skill in .agents/skills/emery/SKILL.md."
- Emery ships with [a skill](agents/SKILL.md) for coding agents. No model has learned Emery yet, so its agents read that, like yours would. Rattle's and Blood's agents had one each, too ([Rattle](agents/rattle/SKILL.md), [Blood](agents/blood/SKILL.md)). The models already know Rust and Ruby.
- Earlier voxel cars, with other rules, helped to improve Emery's skill, and one of its examples counts to 112, the length of this grid.
- An agent could look at its car up to five times. The PNG next to each program is the last picture that its agent saw.
- Two checks could not find the installed compiler. We fixed the search path and repeated those two runs once each (`rattle3` and `blood3`). Only the replacements count. Nobody picked or changed a car.
- For the times, the Rust programs and the Rust from Emery were built with Rust 1.101.0 and the same options: `rustc --edition 2024 -C opt-level=3 -C codegen-units=1`.
- The script that built and drew the cars for the agents isn't here. The way it draws is close to voxel-garage, which has no license. `bench.rb` and `draw.rb` are new.

## Good to know

- **Emery and Rust are close in tokens written**: 6% apart, and single runs overlap. In the finished program, Emery has 25% fewer.
- **Ruby needs 63 of its 142 ms just to start.** On busier computers, it took 20 to 32 times as long as Emery instead of 36.
- **`rustfmt` breaks long lines**, and all six Rust programs went through it.
- **It's six cars per language, one model and one task.** Nobody rated the cars, so pick your own favorite.

## Credit

The idea and the size of the grid come from [voxel-garage](https://github.com/bebuu-998/voxel-garage) and [the post about it](https://x.com/bebuu_ai/status/2136414631610773520). The brief was written for this benchmark, but its list of car parts follows the one in voxel-garage. Nothing else here is from there.

[MIT license](LICENSE)
