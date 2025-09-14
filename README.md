## Tournament Calculation Coding Challenge

> A tournament calculation coding challenge for an interview written in Rust 🦀.

**Exercise**

```
Write a program that reads in the sports.txt input file and:
- Finds the team with the largest average margin of victory, and outputs that team and average.
  - Example output (any format with the team name and average margin is fine):
    - A: 5.2
- For each team, output all the teams that team dominates. Both the teams and the teams they dominate
should be output in alphabetical order. If a given team does not dominate any teams, you may skip
outputting it.
  - Example output: (any format with 1 dominating team per line is fine)
    - A: B, C
      B: C
      C: (this line may be omitted in your output)
```

**Requirements**

- Install [Rust](https://www.rust-lang.org/) 2024 Edition

**Execution Instructions**

1.  From the terminal, within root dir of repo: `$ cargo run`

The expected result should output "success: results.txt" with the file ./results.txt created in the root project directory.
