use std::collections::{BTreeMap, BTreeSet, VecDeque};

fn parse_graph(input: &str) -> (Vec<u64>, Vec<Vec<usize>>) {
    let mut edges = Vec::new();
    let mut ids = BTreeSet::new();

    for line in input.lines().filter(|line| !line.trim().is_empty()) {
        let (light, connected) = line.split_once('-').expect("invalid connection line");
        let light = light.parse::<u64>().expect("invalid light ID");
        ids.insert(light);

        for other in connected.split(',') {
            let other = other.parse::<u64>().expect("invalid connected light ID");
            ids.insert(other);
            edges.push((light, other));
        }
    }

    let ids: Vec<u64> = ids.into_iter().collect();
    let indices: BTreeMap<u64, usize> = ids
        .iter()
        .enumerate()
        .map(|(index, &id)| (id, index))
        .collect();
    let mut adjacency = vec![Vec::new(); ids.len()];

    for (a, b) in edges {
        let a = indices[&a];
        let b = indices[&b];
        adjacency[a].push(b);
        adjacency[b].push(a);
    }

    (ids, adjacency)
}

fn distances(adjacency: &[Vec<usize>], start: usize) -> Vec<usize> {
    let mut distances = vec![usize::MAX; adjacency.len()];
    let mut queue = VecDeque::from([start]);
    distances[start] = 0;

    while let Some(light) = queue.pop_front() {
        for &next in &adjacency[light] {
            if distances[next] == usize::MAX {
                distances[next] = distances[light] + 1;
                queue.push_back(next);
            }
        }
    }

    assert!(
        distances.iter().all(|&distance| distance != usize::MAX),
        "light grid is disconnected"
    );
    distances
}

fn eccentricity(adjacency: &[Vec<usize>], start: usize) -> usize {
    distances(adjacency, start).into_iter().max().unwrap()
}

fn part1(input: &str) -> u64 {
    let (ids, adjacency) = parse_graph(input);
    let minimum_eccentricity = (0..ids.len())
        .map(|light| eccentricity(&adjacency, light))
        .min()
        .expect("empty light grid");
    let centers: Vec<u64> = (0..ids.len())
        .filter(|&light| eccentricity(&adjacency, light) == minimum_eccentricity)
        .map(|light| ids[light])
        .collect();

    assert_eq!(centers.len(), 1, "grid does not have a unique middle light");
    centers[0]
}

type Point = (i64, i64);

fn grid_coordinates(ids: &[u64], adjacency: &[Vec<usize>]) -> Vec<Point> {
    let side = (1usize..)
        .find(|side| side * side >= ids.len())
        .expect("empty light grid");
    assert_eq!(side * side, ids.len(), "light grid is not square");
    assert!(side > 1, "light grid is too small");

    let corners: Vec<usize> = (0..ids.len())
        .filter(|&light| adjacency[light].len() == 2)
        .collect();
    assert_eq!(corners.len(), 4, "grid does not have four corners");

    let origin = corners[0];
    let from_origin = distances(adjacency, origin);
    let mut adjacent_corners = corners
        .iter()
        .copied()
        .filter(|&corner| from_origin[corner] == side - 1);
    let a = adjacent_corners.next().expect("missing horizontal corner");
    let b = adjacent_corners.next().expect("missing vertical corner");
    assert!(adjacent_corners.next().is_none());
    let from_a = distances(adjacency, a);
    let from_b = distances(adjacency, b);

    (0..ids.len())
        .map(|light| {
            let x = from_origin[light] + side - 1 - from_a[light];
            let y = from_origin[light] + side - 1 - from_b[light];
            assert_eq!(x % 2, 0);
            assert_eq!(y % 2, 0);
            let (x, y) = (x as i64 / 2, y as i64 / 2);
            assert!(x >= 0 && x < side as i64);
            assert!(y >= 0 && y < side as i64);
            (x, y)
        })
        .collect()
}

fn oriented_position(input: &str, anchors: [(u64, Point); 3], target: u64) -> Point {
    let (ids, adjacency) = parse_graph(input);
    let coordinates = grid_coordinates(&ids, &adjacency);
    let coordinate_of = |id| {
        let light = ids
            .iter()
            .position(|&candidate| candidate == id)
            .expect("unknown light ID");
        coordinates[light]
    };
    let source = anchors.map(|(id, _)| coordinate_of(id));
    let destinations = anchors.map(|(_, point)| point);
    let target = coordinate_of(target);
    let mut results = Vec::new();

    // Try every rotation and reflection of the square grid. Translation is
    // determined by the first anchor, and the other two anchors validate it.
    for swap_axes in [false, true] {
        for x_sign in [-1, 1] {
            for y_sign in [-1, 1] {
                let transform = |(x, y): Point| {
                    if swap_axes {
                        (x_sign * y, y_sign * x)
                    } else {
                        (x_sign * x, y_sign * y)
                    }
                };
                let transformed_origin = transform(source[0]);
                let translation = (
                    destinations[0].0 - transformed_origin.0,
                    destinations[0].1 - transformed_origin.1,
                );
                let translate = |(x, y): Point| (x + translation.0, y + translation.1);

                if (0..3).all(|index| {
                    translate(transform(source[index])) == destinations[index]
                }) {
                    results.push(translate(transform(target)));
                }
            }
        }
    }

    results.sort_unstable();
    results.dedup();
    assert_eq!(results.len(), 1, "grid orientation is ambiguous");
    results[0]
}

fn part2(input: &str) -> Point {
    oriented_position(
        input,
        [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))],
        2026,
    )
}

fn main() {
    let input = aoc::read_input("inputs/day-06a.txt");
    println!("Part 1: {}", part1(&input));
    let part2 = part2(&input);
    println!("Part 2: {},{}", part2.0, part2.1);
}

#[cfg(test)]
mod tests {
    use super::{oriented_position, part1};

    const EXAMPLE: &str = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3\n";

    #[test]
    fn example_middle_light() {
        assert_eq!(part1(EXAMPLE), 6);
    }

    #[test]
    fn example_oriented_light() {
        let position = oriented_position(
            EXAMPLE,
            [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))],
            7,
        );
        assert_eq!(position, (12, 22));
    }
}
