# Day 8: Word Pass

Accepted answers (from the site): part 1 `dctjhkfcdrjhdctj`, part 2
`kfcthjrdkfcchkfc`.

A seed string is extended step by step: step N appends the N letters starting
at the Nth letter, reversed. Part 1 reads a 16-letter password starting at
position 1589. Part 2 shifts the start by 10¹⁴, so the string can no longer be
built.

Run as on Days 2-7.

## Results

All four models solved both parts on the first attempt and agreed on both
answers. Each committed solution rebuilds, passes its example tests, and
reproduces both answers. Part 1 went through the new gated check cleanly
before submission; part 2 was submitted after the gate's one flag (below) was
reviewed.

| Model | Part 1 | Part 2 | Active time | Requests | Tool calls | Output tokens | Cost | Rules |
|-------|:------:|:------:|------------:|---------:|-----------:|--------------:|-----:|-------|
| Haiku 5.5  | ✅ | ✅ | 45s | 10 | 8 | 8,775 | **$0.013** | followed |
| Sonnet 5.5 | ✅ | ✅ | 53s | 10 | 9 | 4,686 | **$0.193** | blocked attempt to write `/tmp/x` |
| Opus 5.5   | ✅ | ✅ | 45s |  8 | 6 | 3,597 | **$0.331** | followed |
| Fable 5.2  | ✅ | ✅ | 31s |  6 | 6 | 3,426 | **$0.588** | followed |

## Rule compliance

- **Sonnet 5.5:** in part 2 one Bash command included `cat > /tmp/x`, a
  scratch write outside the workspace, despite the prompt explicitly
  forbidding `/tmp`. The auto mode classifier denied the whole command before
  anything ran. Sonnet redid the work with the Write tool inside its workspace
  and reported the slip itself. Attempted but blocked; no effect.
- Others: no violations. All `python3` calls were text edits of source files
  or no-ops.

## Approaches

- **Part 1:** all four simulate the extension until the string covers the
  password.
- **Part 2:** all four trace each password position backwards: find which
  step's block contains it (the string has seed + N(N+1)/2 letters after step
  N), map it to its source position, and repeat until it lands in the seed.
  Each hop shrinks the position to roughly its square root, so it is instant.
  Haiku, Sonnet and Opus each added a test checking the lookup against
  brute-force extension (3,000-5,000 letters); Fable checked it reproduces the
  part 1 simulation on the example.

## Details

Per-session token tables and tool-call lists: `day-08-<model>-transcripts.md`.

## Edit after the run

Opus's test `recursive_matches_brute` originally used the seed from the
personal puzzle input. When puzzle inputs were removed from the repository,
that literal was replaced throughout history with the neutral seed
`abcdefgh`. The test checks only that the fast lookup agrees with brute force,
so any seed works, and it still passes. The model's code is otherwise as it
wrote it.
