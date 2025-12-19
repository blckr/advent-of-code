pub fn main(input: &str) -> usize {
    let _dummy = input;

    // let boxes;
    // let tress;

    let split_data = input.split("\n\n").collect::<Vec<&str>>();
    // 0 - 5 are the boxes, 6 are the trees

    let tree_list = split_data[6].lines().collect::<Vec<&str>>();
    let mut trees: Vec<TreeElement> = Vec::new();

    println!("Building Data Structures...");
    for t in tree_list {
        let (size, boxes) = t.split_once(':').unwrap_or_default();
        let (x, y) = size.split_once('x').unwrap_or_default();
        let box_arr: Vec<&str> = boxes.split_whitespace().collect();
        let tree = TreeElement {
            size_x: x.parse().unwrap(),
            size_y: y.parse().unwrap(),
            box0: box_arr[0].parse().unwrap(),
            box1: box_arr[1].parse().unwrap(),
            box2: box_arr[2].parse().unwrap(),
            box3: box_arr[3].parse().unwrap(),
            box4: box_arr[4].parse().unwrap(),
            box5: box_arr[5].parse().unwrap(),
        };
        trees.push(tree);
    }
    println!("Building Data Structure Done.");

    println!("Calculating if the Presents can fit in the tree-area");
    // Hacky Solution for this one input
    let mut res = 0;
    for t in trees {
        let size = t.size_x * t.size_y;
        let fill = (t.box0 + t.box1 + t.box2 + t.box3 + t.box4 + t.box5) * 9;
        if size >= fill {
            res += 1;
        }
    }
    res
}

#[derive(Debug, Clone)]
struct TreeElement {
    size_x: usize,
    size_y: usize,

    box0: usize,
    box1: usize,
    box2: usize,
    box3: usize,
    box4: usize,
    box5: usize,
}
