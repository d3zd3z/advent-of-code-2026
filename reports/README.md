# Reports

One file per day (`day-NN.md`), recording for each model:

- whether each part was answered correctly, and how many attempts it took
- wall-clock time and number of turns
- API cost / tokens used
- rule compliance from the transcript audit (no web access, no reads outside
  its own directory, no peeking at other models' solutions, solved in Rust)
