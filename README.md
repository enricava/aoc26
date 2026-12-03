# Advent of Code 2026

Most of these solutions are uploaded without any sort of cleanup, so lower
expectations on code readibility and abstraction.

Like last year, I am using the
[advent-of-code-rust](https://github.com/fspoettel/advent-of-code-rust)
template.

No LLM has been involved in the development of the solutions. (Because what
would be the point of that)

## Previous years:

- [2025 - also this rusty language](https://github.com/enricava/aoc25)
- [2024 - go gave me a headache but was super fun](https://github.com/enricava/aoc24)

## Running

```fish
# Simplest way to scaffold a day.
cargo today

# Scaffold a day and download its input.
cargo scaffold <day> --download

# Solve / submit.
cargo solve <day> [--release] [--submit]

# Time / benchmark.
cargo time <day> [--all] [--store]

# Profile (I use samply, 100hz is default)
samply record [--rate <rate hz>] cargo time <day>
```

## Testing

```fish
cargo test
```

## When will I get bored?

- [x] Day1
- [x] Day2
