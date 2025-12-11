use std::collections::HashMap;

pub fn main(input: &str) -> usize {
    let data_str: Vec<&str> = input.lines().collect();
    let mut data: Vec<(i64, i64)> = Vec::new();

    println!("Parse the input");
    for dat in &data_str {
        let (a, b) = dat.split_once(',').unwrap();
        let ax: i64 = a.parse().unwrap();
        let bx: i64 = b.parse().unwrap();
        data.push((ax, bx));
    }

    let compressed_x = compress_coordinates(data.iter().map(|(x, _)| *x).collect());
    let compressed_y = compress_coordinates(data.iter().map(|(_, y)| *y).collect());

    println!(
        "Creating a field {} x {}",
        compressed_x.len(),
        compressed_y.len()
    );

    let mut field = vec![vec![None; compressed_x.len()]; compressed_y.len()];

    println!("Filling lines");
    fill_lines(&data, &compressed_x, &compressed_y, &mut field);
    println!("Filling the inside");
    fill_inside(&mut field);

    // println!("{compressed_x:?}");
    // println!("{compressed_y:?}");

    println!("Searching for the maximal valid rectangle");
    let (mut x1_res, mut y1_res) = (0, 0);
    let (mut x2_res, mut y2_res) = (0, 0);
    let mut max_size = 0;
    for i in 0..data.len() {
        for j in i + 1..data.len() {
            let (x1, y1) = data[i];
            let (x2, y2) = data[j];

            let size = ((x2 - x1).abs() + 1) * ((y2 - y1).abs() + 1);
            if size > max_size {
                let min_x = compressed_x[&x1.min(x2)];
                let min_y = compressed_y[&y1.min(y2)];
                let max_x = compressed_x[&x1.max(x2)];
                let max_y = compressed_y[&y1.max(y2)];

                if valid_rect(&field, min_x, min_y, max_x, max_y) {
                    max_size = max_size.max(size);
                    (x1_res, y1_res) = data[i];
                    (x2_res, y2_res) = data[j];
                }
            }
        }
    }
    println!(
        "The largest rectangle gets build by:\n\tPoint 1: ({x1_res}),({y1_res})\n\tPoint 2: ({x2_res}),({y2_res})"
    );

    max_size as usize
}

fn compress_coordinates(mut coords: Vec<i64>) -> HashMap<i64, usize> {
    coords.sort_unstable();
    coords.dedup();

    let mut compressed = HashMap::new();
    for (i, &coord) in coords.iter().enumerate() {
        compressed.insert(coord, i);
    }

    compressed
}

fn fill_lines(
    data: &Vec<(i64, i64)>,
    compressed_x: &HashMap<i64, usize>,
    compressed_y: &HashMap<i64, usize>,
    field: &mut [Vec<Option<usize>>],
) {
    for i in 0..data.len() {
        let (x1, y1) = data[i];
        let (x2, y2) = data[(i + 1) % data.len()];

        let cx1 = compressed_x[&x1];
        let cy1 = compressed_y[&y1];
        let cx2 = compressed_x[&x2];
        let cy2 = compressed_y[&y2];

        if cx1 == cx2 {
            for y in cy1.min(cy2) + 1..cy1.max(cy2) {
                field[y][cx1] = Some(i);
            }
        } else if cy1 == cy2 {
            for x in cx1.min(cx2)..=cx1.max(cx2) {
                field[cy1][x] = Some(i);
            }
        }
    }
}

fn fill_inside(field: &mut [Vec<Option<usize>>]) {
    for y in 0..field.len() {
        let mut fill = None;

        for x in 0..field[0].len() {
            if field[y][x].is_some() {
                if fill.is_none() {
                    fill = field[y][x];
                } else if fill != field[y][x] {
                    fill = None;
                }
            } else if fill.is_some() {
                field[y][x] = fill;
            }
        }
    }
}

fn valid_rect(
    field: &[Vec<Option<usize>>],
    min_x: usize,
    min_y: usize,
    max_x: usize,
    max_y: usize,
) -> bool {
    for y in min_y..=max_y {
        for x in min_x..=max_x {
            if field[y][x].is_none() {
                return false;
            }
        }
    }

    true
}
