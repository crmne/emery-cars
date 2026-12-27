# 18 voxel sports cars

18 AI agents got the same brief: write a program that draws a red sports car out of voxels. Six wrote it in Emery, six in Rust and six in Ruby, and here are their programs, the numbers, and a script that checks them.

![The 18 cars in three rows: six in Emery, six in Rust, six in Ruby](cars.png)

[Emery](https://emery-lang.org) looks like Ruby and compiles to Rust. It isn't released yet, so this repository also has the Rust that it made from the six Emery programs. To check the results, you only need Ruby and Rust.

## Results

The middle value (median) of six cars:

| | Emery | Rust | Ruby |
| --- | ---: | ---: | ---: |
| Tokens the agent wrote in total | 5,375 | 5,723 | 6,514 |
| Tokens in the finished program | 2,887 | 3,873 | 3,211 |
| Lines in the finished program | 204 | 378 | 253 |
| Time of the whole program | 3.9 ms | 7.5 ms | 142 ms |

- **In total** is everything the agent wrote: the program, corrections, commands, messages and thinking.
- **The finished program** is counted without blank lines and lines with only a comment, and its tokens with [tiktoken](https://github.com/openai/tiktoken) and `o200k_base`.
- **The time** goes from the start of a program to its end, on a laptop with an AMD Ryzen AI 9 HX 370 and no other job running. Ruby was 4.0.10, and its YJIT didn't make it faster.

[cars.csv](cars.csv) has every number for every car, the tokens that each agent read included.

## Check it

You need Ruby 3.2 or newer and [Rust](https://rustup.rs) 1.94 or newer. This takes about a minute:

```sh
ruby bench.rb
```

It builds the programs, checks that each one still draws the same car, and times them in turns. After that, `ruby draw.rb` draws the picture above. `python3 count.py` counts the tokens and lines again.

You can't check the tokens in total, the thinking, the tokens read, and the numbers of checks and failed builds. They come from the logs of the agents. I don't publish those, because they are full of paths and settings of my computer.

## How it was done

Each agent was GPT-6.3 Astra at medium effort in Codex 0.180.0. On December 26, 2026, each one started in a folder of its own with this command:

```sh
codex exec -m gpt-6.3-astra --effort medium --web-search disabled --no-subagents --no-read-memories \
  --ignore-user-config -s workspace-write --skip-git-repo-check --json "$(cat TASK.txt)"
```

- [agents/TASK.txt](agents/TASK.txt) is the brief. `LANGUAGE` and `NAME` stood for the language and the file. `HELP` was "Rust 1.101.0 is installed." or "Ruby 4.0.10 is installed." For Emery it was "Emery looks like Ruby and compiles to Rust. The `emery` command is installed, and its guide is the skill in .agents/skills/emery/SKILL.md."
- [agents/SKILL.md](agents/SKILL.md) is that guide.
- An agent could look at its car up to five times. The PNG next to each program is the last picture that its agent saw.
- One agent made each car. No run was repeated or left out, and nobody picked or changed a car.
- For the times, the Rust programs and the Rust from Emery were built with Rust 1.101.0 and the same options: `rustc --edition 2024 -C opt-level=3 -C codegen-units=1`.
- The script that built and drew the cars for the agents isn't here. The way it draws is close to voxel-garage, which has no license. `bench.rb` and `draw.rb` are new.

## What these numbers don't show

- **Emery and Rust are close in tokens.** They are 6% apart in total, and single runs overlap: 4,971 to 6,218 for Emery, 5,160 to 6,154 for Rust.
- **The Emery agents had help.** They got a guide of 2,349 tokens, and the others got none. Reading isn't in the total. The guide also says how to write: short forms, whole numbers unless something says otherwise, and `case` for a curve.
- **The guide knew the task.** Earlier rounds of voxel cars had other rules and aren't in this repository. The guide was improved between them, and one of its examples counts to 112, the length of this grid.
- **Emery doesn't make Rust faster.** The same code runs at the same speed in both. These Emery programs are faster because their agents wrote them another way. All six Rust programs calculate the whole car in decimal numbers and call `hypot` about once for every voxel. Five of the six Emery programs use decimal numbers almost only for the wheels, and the sixth is the slowest of them. The Rust programs run about twice as many instructions (60 million against 28 million, counted with Valgrind).
- **The distance to Ruby depends on the computer.** On the quiet laptop of the table, Ruby takes 36 times as long as Emery and 19 times as long as Rust. While it was busy with other work, it was 32 times for Emery, and two other busy computers gave 20 to 27 times.
- **Ruby's own start is part of its time.** `bench.rb` times an empty Ruby program too. That alone takes 61 of the 142 ms, or 43%.
- **Three of the six Emery agents had a failed build**, with four failed builds in all. None of the others had one.
- **Lines depend on the formatter.** All six Rust programs went through `rustfmt`, which breaks long lines. Of the others, only one Ruby program went through a formatter.
- **The agents saw more than the brief.** All 18 also loaded my general instructions for coding agents, which are about my computers. Up to 133 of the tokens that an agent wrote are commands that follow from them.
- **Nobody rated the cars.** A plainer car needs less code.
- **It's six cars per language, one model and one task.**

## Credit

The idea and the size of the grid come from [voxel-garage](https://github.com/bebuu-998/voxel-garage) and [the post about it](https://x.com/bebuu_ai/status/2136414631610773520). The brief was written for this benchmark, but its list of car parts follows the one in voxel-garage. Nothing else here is from there.

[MIT license](LICENSE)
