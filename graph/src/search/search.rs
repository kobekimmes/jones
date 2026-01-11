use crate::parser::{Root, Node, Way};

#[derive(Debug)]
pub struct Graph {
    pub nodes: std::collections::HashMap<i64, Node>, // map of node ids to node structs
    pub edges: std::collections::HashMap<i64, std::collections::HashMap<i64, f64>>, // map of node ids to a map of neigboring ids to distance. Adjacency structure
}

#[derive(Debug)]
pub struct Path {
    pub nodes: Vec<Node>, // ordered list of nodes representing a connected path of nodes from nodes[0] to nodes[nodes.len() - 1]
}

fn build_graph(r: Root) -> std::io::Result<Graph> {

    let mut edges: std::collections::HashMap<i64, std::collections::HashMap<i64, f64>> = std::collections::HashMap::new(); // initialize map with matching type

    for (way_id, way) in &r.ways { // loop through all 'ways'
        for i in 0..way.refs.len()-1 { // for each pair of node ids in a way

            let id1 = way.refs[i];
            let id2 = way.refs[i+1];
            let n1 = r.nodes.get(&id1).expect("Unable to retrieve node struct, faulty Way reference"); // retrieve the node struct from the lut via its id
            let n2 = r.nodes.get(&id2).expect("Unable to retrieve node struct, faulty Way reference");

            let d = haversine(n1.lat, n1.lon, n2.lat, n2.lon); // compute the real-world distance between each node

            edges.entry(id1).or_default().insert(id2, d); // insert the pair into the edge map and include its distance, we do this to represent bi-directionality
            edges.entry(id2).or_default().insert(id1, d); // we can get away with this by giving 'edges' an explicit typing
        }
    }

    Ok(
        Graph {
            nodes: r.nodes,
            edges: edges,
        }
    )
}

impl Graph {
    pub fn new(r: Root) -> Self {
        build_graph(r).unwrap()
    }

}

impl std::fmt::Display for Graph {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "<Graph: nodes={:#?}, edges={:#?}>", self.nodes, self.edges)
    }
}

// impl std::fmt::Display for Path {
//     fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
//         write!(f, "<Path: nodes={:#?}, real_world_distance={:#?}>", self.nodes, self.real_world_distance)
//     }
// }

// Approaches to constructing paths --> https://stackoverflow.com/questions/8922060/how-to-trace-the-path-in-a-breadth-first-search
//  1. build as you go; in bfs, maintain a queue of not just nodes, but paths themselves
//  2. backtrace; create a parent mapping, this might only work in structures like trees where each child has only one parent

#[derive(Debug)]
struct OrderedNode {
    id: i64,
    f_score: f64,
}

impl Eq for OrderedNode {}

impl Ord for OrderedNode {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.f_score.total_cmp(&other.f_score)
    }
}

impl PartialEq for OrderedNode {
    fn eq(&self, other: &Self) -> bool {
        self.f_score == other.f_score
    }
}

impl PartialOrd for OrderedNode {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl std::fmt::Display for OrderedNode {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(
            f, "<OrderedNode:
                  id={}, 
                  f_score={}
                \r>", 
            self.id, self.f_score
        )
    }
}

/////////////////////////
//  Weighted searches  //
/////////////////////////


pub fn astar(g: &Graph, start: i64, end: i64) -> Option<Vec<i64>> {
    // Priority queue storing node ids and f(n)
    let mut pq: std::collections::BinaryHeap<OrderedNode> = std::collections::BinaryHeap::new();
    let mut seen: std::collections::HashSet<i64> = std::collections::HashSet::new();
    let mut parents: std::collections::HashMap<i64, i64> = std::collections::HashMap::new();

    // f(n) = g(n) + h(n)
    // f(n): distance function of start to node n
    // g(n): shortest known distance from start to n
    // h(n): heuristic function, straightline distance 
    let mut g_scores: std::collections::HashMap<i64, f64> = std::collections::HashMap::new();
    for id in g.nodes.keys() {
        g_scores.insert(*id, f64::MAX);
    }
    g_scores.insert(start, 0.0);

    // println!("g_scores: {:#?}", g_scores);

    let node_start = &g.nodes[&start];
    let node_end = &g.nodes[&end];
    
    pq.push(
        OrderedNode {
            id: start,
            f_score: haversine_between_nodes(&node_start, &node_end)
        }
    );
    seen.insert(start);

    while let Some(current) = pq.pop() {

        // println!("pq: {:#?}", pq);

        // println!("current: {:#?}", current);

        let current_id = current.id;
        let current_node = &g.nodes[&current_id];

        if current_id == end {
            return Some(backtrace_iter(end, start, &parents));
            // return Some(backtrace_rec(end, &parents));
        }

        if let Some(neigbors) = g.edges.get(&current_id) {

            // println!("{:#?}", neigbors);

            for (neighbor_id, neighbor_distance) in neigbors {

                let neighbor_node = &g.nodes[neighbor_id];
                let g_score = g_scores[&current_id] + neighbor_distance;

                // println!("tentative g_score: {}, current g_score: {}", g_score, g_scores[neighbor_id]);

                if g_score < g_scores[neighbor_id] {

                    let neighbor_node = &g.nodes[&neighbor_id];
                    let h_score = haversine_between_nodes(&current_node, &neighbor_node);
                    let f_score = g_score + h_score;

                    g_scores.insert(*neighbor_id, g_score);

                    if !seen.contains(&neighbor_id) {
                        parents.insert(*neighbor_id, current_id);
                        pq.push(
                            OrderedNode {
                                id: *neighbor_id,  
                                f_score
                            }
                        );
                        seen.insert(*neighbor_id);
                    }
                }
            }
        }
    }
    None
}


pub fn dijkstras(g: &Graph, start: i64, end: i64) -> Option<Vec<i64>> {
    let mut q: std::collections::VecDeque<i64> = std::collections::VecDeque::new();
    let mut seen: std::collections::HashSet<i64> = std::collections::HashSet::new();
    let mut parents: std::collections::HashMap<i64, i64> = std::collections::HashMap::new();

    // distance from start node to current node
    let mut distances: std::collections::HashMap<i64, f64> = std::collections::HashMap::new();
    for id in g.nodes.keys() {
        distances.insert(*id, f64::MAX);
    }
    distances.insert(start, 0.0);
    
    q.push_back(start);
    seen.insert(start);

    while let Some(current_id) = q.pop_front() {

        let current_node = &g.nodes[&current_id];

        if current_id == end {
            // return Some(backtrace_iter(end, start, &parents));
            return Some(backtrace_rec(end, &parents));
        }

        if let Some(neigbors) = g.edges.get(&current_id) {

            for (neighbor_id, neighbor_distance) in neigbors {

                let neighbor_distance_from_start = distances[&current_id] + neighbor_distance;

                if neighbor_distance_from_start < distances[neighbor_id] {
                    distances.insert(*neighbor_id, neighbor_distance_from_start);
                    if !seen.contains(&neighbor_id) {
                        parents.insert(*neighbor_id, current_id);
                        q.push_back(*neighbor_id);
                        seen.insert(*neighbor_id);
                    }
                }
            }
        }
    }
    None
}  


//////////////////////////
// Un-weighted searches //
//////////////////////////

pub fn bfs(g: &Graph, start: i64, end: i64, kind: &str) -> Option<Vec<i64>> {
    match kind {
        "parent_map" => bfs_parent_map(g, start, end),
        "path_tracker" => bfs_path_tracker(g, start, end),
        _ => None
    }
}

pub fn dfs(g: &Graph, start: i64, end: i64) -> Option<Vec<i64>> {
    let mut seen = std::collections::HashSet::new();
    let mut cur_path = Vec::new();

    dfs_helper(g, start, end, &mut seen, &mut cur_path)
    
}

//////////////////////
// Helper functions //
//////////////////////

fn dfs_helper(g: &Graph, start: i64, end: i64, seen: &mut std::collections::HashSet<i64>, cur_path: &mut Vec<i64>) -> Option<Vec<i64>> {

    if seen.contains(&start) {
        return None;
    }

    seen.insert(start);
    cur_path.push(start);

    if start == end {
        return Some(cur_path.clone());
    }

    if let Some(neigbors) = g.edges.get(&start) {
        for (node_id, distance) in neigbors {
            if let Some(path) = dfs_helper(g, *node_id, end, seen, cur_path) {
                return Some(path)
            }
        }
    }

    cur_path.pop();
    None
    
}

fn bfs_parent_map(g: &Graph, start: i64, end: i64) -> Option<Vec<i64>> {
    let mut q: std::collections::VecDeque<i64> = std::collections::VecDeque::new();
    let mut seen: std::collections::HashSet<i64> = std::collections::HashSet::new();
    let mut parents: std::collections::HashMap<i64, i64> = std::collections::HashMap::new();

    q.push_back(start);
    seen.insert(start);

    while !q.is_empty() {

        let cur_id = q.pop_front().unwrap();

        if cur_id == end {
            // return Some(backtrace_iter(end, start, &parents));
            return Some(backtrace_rec(end, &parents));
        }

        if let Some(neigbors) = g.edges.get(&cur_id) {
            for (node_id, distance) in neigbors {
                if !seen.contains(&node_id) {
                    parents.insert(*node_id, cur_id);
                    q.push_back(*node_id);
                    seen.insert(*node_id);
                }
            }
        }
    }
    
    None

}

fn bfs_path_tracker(g: &Graph, start: i64, end: i64) -> Option<Vec<i64>> {

    let mut q: std::collections::VecDeque<Vec<i64>> = std::collections::VecDeque::new();
    let mut seen = std::collections::HashSet::new();

    q.push_back(vec![start]);
    seen.insert(start);

    while let Some(cur_path) = q.pop_front() {
        let cur_id = *cur_path.last().unwrap();

        if cur_id == end {
            return Some(cur_path);
        }

        if let Some(neigbors) = g.edges.get(&cur_id) {
            for (node_id, distance) in neigbors {
                if !seen.contains(&node_id) {
                    let mut new_path = cur_path.clone();
                    new_path.push(*node_id);
                    q.push_back(new_path);
                    seen.insert(*node_id);
                }
            }
        }
    }
    
    None

}

fn backtrace_iter(start: i64, end: i64, parents: &std::collections::HashMap<i64, i64>) -> Vec<i64> {
    let mut path = vec![start];
    let mut cur = start;
    while cur != end {
        cur = parents[&cur];
        path.push(cur);
    }
    path.reverse();
    path
}

fn backtrace_rec(cur_id: i64, parents: &std::collections::HashMap<i64, i64>) -> Vec<i64> {
    if parents.contains_key(&cur_id) {
        let mut path = backtrace_rec(parents[&cur_id], parents);
        path.push(cur_id);
        return path;
    }
    else {
        return vec![cur_id];
    }
}

fn haversine(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 {
    let r = 6_371_000.0;

    let dlat = (lat2 - lat1).to_radians();
    let dlon = (lon2 - lon1).to_radians();

    let lat1_rad = lat1.to_radians();
    let lat2_rad = lat2.to_radians();

    let h = (dlat / 2.0).sin().powi(2)
        + lat1_rad.cos() * lat2_rad.cos() * (dlon / 2.0).sin().powi(2);

    2.0 * r * h.sqrt().asin()
}

fn haversine_between_nodes(n1: &Node, n2: &Node) -> f64 {
    haversine(n1.lat, n1.lon, n2.lat, n2.lon)
}

pub fn real_world_path_length(g: &Graph, path: &Vec<i64>) -> f64 {

    let mut total_distance = 0.0;

    for i in 0..path.len()-1 {
        let id1 = path[i];
        let id2 = path[i+1];

        total_distance += g.edges[&id1][&id2];
    }
    total_distance
}