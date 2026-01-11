mod parser;
mod search;

fn main() {
    println!("Hello, world!");

    let args: Vec<String> = std::env::args().collect();
    let filename = &args[1];

    println!("Parsing XML: '{}'", filename);

    let root = parser::parse(filename).unwrap();
    // println!("{}", root);
    // println!("nodes: {:#?}", root.nodes);
    // println!("ways: {:#?}", root.ways);

    let g = search::Graph::new(root);
    // println!("{}", g);
    // println!("edges: {:#?}", g.edges);
    // println!("nodes: {:#?}", g.nodes);

    // println!("{}: {:#?}", 33315439, g.edges.get(&33315439).unwrap());
    // println!("{}: {:#?}", (11506223482 as i64), g.edges.get(&(11506223482 as i64)).unwrap());
    // println!("{}: {:#?}", 1817826603, g.edges.get(&1817826603).unwrap());
    // println!("{}: {:#?}", 33315517, g.edges.get(&33315517).unwrap());


    let p1 = search::bfs(&g, 33315439, 33315517, "parent_map");
    let p2 = search::bfs(&g, 33315439, 33315517, "path_tracker");
    let p3 = search::dfs(&g, 33315439, 33315517);
    let p4 = search::astar(&g, 33315439, 33315517);
    let p5 = search::dijkstras(&g, 33315439, 33315517);
    println!("BFS: {:#?}\nDistance: {}", p1.clone(), search::real_world_path_length(&g, &p1.unwrap()));
    println!("BFS: {:#?}\nDistance: {}", p2.clone(), search::real_world_path_length(&g, &p2.unwrap()));
    println!("DFS: {:#?}\nDistance: {}", p3.clone(), search::real_world_path_length(&g, &p3.unwrap()));
    println!("ASTAR: {:#?}\nDistance: {}", p4.clone(), search::real_world_path_length(&g, &p4.unwrap()));
    println!("DIJKSTRAS: {:#?}\nDistance: {}", p5.clone(), search::real_world_path_length(&g, &p5.unwrap()));
}
