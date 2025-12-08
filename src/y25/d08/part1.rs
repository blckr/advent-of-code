use std::collections::HashMap;

const INPUT: &str = include_str!("../../../inputs/y25/d08/input.txt");
// const INPUT: &str = include_str!("../../../inputs/y25/d08/example.txt");

pub fn main() {
    let data: Vec<&str> = INPUT.lines().collect();
    let mut junc_list: Vec<Junction> = Vec::new();

    for word in data {
        if word.trim().is_empty() {
            continue;
        }

        let (xval, rest) = word.split_once(',').unwrap();
        let (yval, zval) = rest.split_once(',').unwrap();
        let junc = Junction {
            x: xval.parse().unwrap(),
            y: yval.parse().unwrap(),
            z: zval.parse().unwrap(),
        };
        junc_list.push(junc);
    }

    println!("Loaded {} junctions", junc_list.len());

    let mut paths: Vec<Path> = Vec::new();

    for i in 0..junc_list.len() {
        for j in (i + 1)..junc_list.len() {
            let path = Path {
                distance: junc_list[i].calc_dist(&junc_list[j]),
                junc_a: junc_list[i],
                junc_b: junc_list[j],
            };
            paths.push(path);
        }
    }

    paths.sort_by_key(|p| p.distance);

    let mut junction_indices: HashMap<(isize, isize, isize), usize> = HashMap::new();

    for (index, junc) in junc_list.iter().enumerate() {
        junction_indices.insert((junc.x, junc.y, junc.z), index);
    }

    let mut unifind = UnionFind::new(junc_list.len());
    let mut connections = 1;

    for path in paths.iter() {
        if connections >= 1000 {
            break;
        }
        let idx_a = junction_indices[&(path.junc_a.x, path.junc_a.y, path.junc_a.z)];
        let idx_b = junction_indices[&(path.junc_b.x, path.junc_b.y, path.junc_b.z)];

        unifind.union(idx_a, idx_b);
        connections += 1;
    }

    // Collect all circuit sizes from the root nodes
    let mut circuit_sizes: Vec<usize> = Vec::new();

    for i in 0..junc_list.len() {
        let root = unifind.find(i);
        if root == i {
            circuit_sizes.push(unifind.size[i]);
        }
    }

    circuit_sizes.sort_by(|a, b| b.cmp(a));
    let result = circuit_sizes[0] * circuit_sizes[1] * circuit_sizes[2];
    println!("Answer: {}", result);
}

#[derive(Debug, Clone, Copy)]
struct Junction {
    x: isize,
    y: isize,
    z: isize,
}

impl Junction {
    fn calc_dist(&self, other: &Junction) -> isize {
        (self.x - other.x).pow(2) + (self.y - other.y).pow(2) + (self.z - other.z).pow(2)
    }
}

#[derive(Debug, Clone, Copy)]
struct Path {
    distance: isize,
    junc_a: Junction,
    junc_b: Junction,
}

#[derive(Debug, Clone)]
struct UnionFind {
    parent: Vec<usize>,
    size: Vec<usize>,
}

impl UnionFind {
    fn new(n: usize) -> Self {
        UnionFind {
            parent: (0..n).collect(),
            size: vec![1; n],
        }
    }

    fn find(&mut self, x: usize) -> usize {
        if self.parent[x] != x {
            self.parent[x] = self.find(self.parent[x]);
        }
        self.parent[x]
    }

    fn union(&mut self, x: usize, y: usize) -> bool {
        let root_x = self.find(x);
        let root_y = self.find(y);

        if root_x == root_y {
            return false;
        }

        if self.size[root_x] < self.size[root_y] {
            self.parent[root_x] = root_y;
            self.size[root_y] += self.size[root_x];
        } else if self.size[root_x] > self.size[root_y] {
            self.parent[root_y] = root_x;
            self.size[root_x] += self.size[root_y];
        } else {
            self.parent[root_y] = root_x;
            self.size[root_x] += self.size[root_y];
        }
        true
    }
}
