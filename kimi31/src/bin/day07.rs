use std::collections::{BTreeMap, HashMap};

use aoc::read_input;

type Point = (i64, i64);

#[derive(Debug)]
enum Instruction {
    At(Point),
    Offset { offset: Point, from: String },
    Between { first: String, second: String },
}

fn parse_point(input: &str) -> Point {
    let (x, y) = input.split_once(',').expect("invalid coordinates");
    (x.parse().expect("invalid x"), y.parse().expect("invalid y"))
}

fn parse(input: &str) -> HashMap<String, Vec<Instruction>> {
    let mut instructions: HashMap<String, Vec<Instruction>> = HashMap::new();

    for line in input.lines().filter(|line| !line.trim().is_empty()) {
        let (name, description) = line.split_once(" is ").expect("invalid instruction");
        let instruction = if let Some(point) = description.strip_prefix("at ") {
            Instruction::At(parse_point(point))
        } else if let Some(endpoints) = description.strip_prefix("between ") {
            let (first, second) = endpoints.split_once(" and ").expect("invalid midpoint");
            Instruction::Between {
                first: first.to_owned(),
                second: second.to_owned(),
            }
        } else {
            let (offset, from) = description.split_once(" from ").expect("invalid offset");
            Instruction::Offset {
                offset: parse_point(offset),
                from: from.to_owned(),
            }
        };
        instructions
            .entry(name.to_owned())
            .or_default()
            .push(instruction);
    }

    instructions
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Rational {
    numerator: i128,
    denominator: i128,
}

impl Rational {
    fn zero() -> Self {
        Self::integer(0)
    }

    fn integer(numerator: i128) -> Self {
        Self {
            numerator,
            denominator: 1,
        }
    }

    fn new(numerator: i128, denominator: i128) -> Self {
        assert_ne!(denominator, 0, "zero denominator");
        if numerator == 0 {
            return Self::zero();
        }
        let (numerator, denominator) = if denominator < 0 {
            (-numerator, -denominator)
        } else {
            (numerator, denominator)
        };
        let divisor = gcd(numerator, denominator);
        Self {
            numerator: numerator / divisor,
            denominator: denominator / divisor,
        }
    }

    fn is_zero(self) -> bool {
        self.numerator == 0
    }

    fn add(self, other: Self) -> Self {
        Self::new(
            self.numerator * other.denominator + other.numerator * self.denominator,
            self.denominator * other.denominator,
        )
    }

    fn sub(self, other: Self) -> Self {
        Self::new(
            self.numerator * other.denominator - other.numerator * self.denominator,
            self.denominator * other.denominator,
        )
    }

    fn mul(self, other: Self) -> Self {
        Self::new(
            self.numerator * other.numerator,
            self.denominator * other.denominator,
        )
    }

    fn div(self, other: Self) -> Self {
        Self::new(
            self.numerator * other.denominator,
            self.denominator * other.numerator,
        )
    }

    fn as_integer(self) -> i64 {
        assert_eq!(self.denominator, 1, "non-integer coordinate");
        i64::try_from(self.numerator).expect("coordinate out of range")
    }
}

fn gcd(mut a: i128, mut b: i128) -> i128 {
    while b != 0 {
        let remainder = a % b;
        a = b;
        b = remainder;
    }
    a.abs()
}

#[derive(Clone)]
struct Equation {
    coefficients: BTreeMap<usize, Rational>,
    rhs: [Rational; 2],
}

impl Equation {
    fn new(rhs: Point) -> Self {
        Self {
            coefficients: BTreeMap::new(),
            rhs: [
                Rational::integer(rhs.0.into()),
                Rational::integer(rhs.1.into()),
            ],
        }
    }

    fn add_coefficient(&mut self, variable: usize, coefficient: i128) {
        let coefficient = self
            .coefficients
            .get(&variable)
            .copied()
            .unwrap_or_else(Rational::zero)
            .add(Rational::integer(coefficient));
        if coefficient.is_zero() {
            self.coefficients.remove(&variable);
        } else {
            self.coefficients.insert(variable, coefficient);
        }
    }
}

fn variable_index(name: &str, variables: &mut HashMap<String, usize>) -> usize {
    let next = variables.len();
    *variables.entry(name.to_owned()).or_insert(next)
}

fn solve(input: &str, target: &str) -> Point {
    let instructions = parse(input);
    let mut variables = HashMap::new();
    let mut equations = Vec::new();

    for (name, alternatives) in &instructions {
        let output = variable_index(name, &mut variables);
        for instruction in alternatives {
            let mut equation = match instruction {
                Instruction::At(point) => Equation::new(*point),
                Instruction::Offset { offset, .. } => Equation::new(*offset),
                Instruction::Between { .. } => Equation::new((0, 0)),
            };
            match instruction {
                Instruction::At(_) => {
                    equation.add_coefficient(output, 1);
                }
                Instruction::Offset { from, .. } => {
                    equation.add_coefficient(output, 1);
                    equation.add_coefficient(variable_index(from, &mut variables), -1);
                }
                Instruction::Between { first, second } => {
                    equation.add_coefficient(output, 2);
                    equation.add_coefficient(variable_index(first, &mut variables), -1);
                    equation.add_coefficient(variable_index(second, &mut variables), -1);
                }
            }
            equations.push(equation);
        }
    }

    // Reduced row echelon form, with exact arithmetic and two right-hand sides
    // (one for each coordinate). The coefficient matrix is identical for x/y.
    let mut pivot_count = 0;
    let mut pivot_columns = Vec::new();
    for column in 0..variables.len() {
        if pivot_count == equations.len() {
            break;
        }
        let Some(row) = (pivot_count..equations.len()).find(|&row| {
            equations[row]
                .coefficients
                .get(&column)
                .is_some_and(|coefficient| !coefficient.is_zero())
        }) else {
            continue;
        };
        equations.swap(pivot_count, row);

        let pivot_value = equations[pivot_count].coefficients[&column];
        for coefficient in equations[pivot_count].coefficients.values_mut() {
            *coefficient = coefficient.div(pivot_value);
        }
        for value in &mut equations[pivot_count].rhs {
            *value = value.div(pivot_value);
        }

        let pivot = equations[pivot_count].clone();
        for row in 0..equations.len() {
            if row == pivot_count {
                continue;
            }
            let Some(factor) = equations[row].coefficients.get(&column).copied() else {
                continue;
            };
            if factor.is_zero() {
                continue;
            }
            for (&pivot_column, &pivot_coefficient) in &pivot.coefficients {
                let old = equations[row]
                    .coefficients
                    .get(&pivot_column)
                    .copied()
                    .unwrap_or_else(Rational::zero);
                let coefficient = old.sub(factor.mul(pivot_coefficient));
                if coefficient.is_zero() {
                    equations[row].coefficients.remove(&pivot_column);
                } else {
                    equations[row]
                        .coefficients
                        .insert(pivot_column, coefficient);
                }
            }
            for coordinate in 0..2 {
                equations[row].rhs[coordinate] = equations[row].rhs[coordinate]
                    .sub(factor.mul(pivot.rhs[coordinate]));
            }
        }

        pivot_columns.push(column);
        pivot_count += 1;
    }

    for equation in &equations {
        if equation.coefficients.is_empty()
            && equation.rhs.iter().any(|value| !value.is_zero())
        {
            panic!("inconsistent location instructions");
        }
    }

    let target = *variables.get(target).expect("unknown target");
    if let Some(row) = pivot_columns
        .iter()
        .position(|&column| column == target)
    {
        assert_eq!(
            equations[row].coefficients.len(),
            1,
            "target coordinates are not uniquely determined"
        );
        return (
            equations[row].rhs[0].as_integer(),
            equations[row].rhs[1].as_integer(),
        );
    }
    panic!("target coordinates are not uniquely determined");
}

fn main() {
    let input = read_input("inputs/day-07a.txt");
    let (shovel_x, shovel_y) = solve(&input, "SHOVEL");
    let (x, y) = solve(&input, "X");
    println!("Part 1: {shovel_x},{shovel_y}");
    println!("Part 2: {x},{y}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        let input = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";
        assert_eq!(solve(input, "SHOVEL"), (10185, 13797));
    }

    #[test]
    fn resolves_another_target() {
        let input = "A is at 10,20
X is +5,-2 from A";
        assert_eq!(solve(input, "X"), (15, 18));
    }

    #[test]
    fn resolves_instructions_backwards() {
        let input = "X is +5,-2 from A
X is at 15,18
M is between X and B
M is at 20,24";
        assert_eq!(solve(input, "A"), (10, 20));
        assert_eq!(solve(input, "B"), (25, 30));
    }

    #[test]
    fn resolves_simultaneous_instructions() {
        let input = "X is between A and B
A is +2,+4 from X
B is at 10,20";
        assert_eq!(solve(input, "X"), (12, 24));
    }
}
