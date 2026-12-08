This project is a work area to work on the problems for the 2026 Advent of Code.

For this project, our goals are as follows:
- This is explicitly a test of the capabilities of the LLM being used. The model should try to solve
  the problems on its own, resorting to the user only if unable to come up with a solution that runs
  in reasonable time.
- As such, our setup will provide independent areas for multiple models to work on the code in
  isolation. To start with, we will have an area for Haiku, Sonnet, Opus, and Fable.
- For each, the outer model (in this directory) will set up the problem for subsequent models in a
  directory for each.
- The solutions will be implemented in Rust.
- The models should not do web searches for the solutions, nor look an the solutions developed by
  other models.
- After each model runs, the outer model should analyze the transcript to ensure that the
  constraints have been followed. It should collect the data for a report of how well the models
  did, and API costs.

The text of the first problem is at https://adventofcode.com/2026/day/1, within each problem, there
is a small example with data and results for an initial check of the solution. There is also a
download of problem-specific data, that the human will download into a text file, since it varies
per user. The first is in day-01a.txt
