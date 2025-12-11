pub fn main(input: &str) -> usize {
    let data_str: Vec<&str> = input.lines().collect();
    let mut data: Vec<(usize, usize)> = Vec::new();
    for dat in data_str {
        let (a, b) = dat.split_once(',').unwrap();
        let ax: usize = a.parse().unwrap();
        let bx: usize = b.parse().unwrap();
        data.push((ax, bx));
    }
    let mut l_tile_1 = (0, 0);
    let mut l_tile_2 = (0, 0);
    let mut largest: usize = 0;
    for i in 0..data.len() {
        for j in (i + 1)..data.len() {
            let xmax = data[i].0.max(data[j].0);
            let xmin = data[i].0.min(data[j].0);
            let ymax = data[i].1.max(data[j].1);
            let ymin = data[i].1.min(data[j].1);

            let res = (xmax - xmin + 1) * (ymax - ymin + 1);
            if res > largest {
                largest = res;
                l_tile_1 = data[i];
                l_tile_2 = data[j];
            }
        }
    }
    println!(
        "Largest Area are from those tiles:\n\t{:?}\n\t{:?}",
        l_tile_1, l_tile_2
    );

    largest
}
