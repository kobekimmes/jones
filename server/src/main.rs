
use graph::{
    parser::{parse, Root, Node, Way},
    search::{Graph, astar, dijkstras, bfs, dfs}
};

use axum::{
    extract::{Extension, Query},
    routing::get,
    Json, Router, serve
};
use serde::Serialize;
use std::{collections::HashMap, sync::Arc};


#[derive(serde::Serialize)]
struct GraphResponse {
    nodes: HashMap<i64, Node>,
    edges: HashMap<i64, HashMap<i64, f64>>,
}

#[derive(serde::Serialize)]
struct PathResponse {
    nodes: Vec<i64>
}

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().collect();
    let filename = &args[1];

    let root = parse(filename).unwrap();
    let graph = std::sync::Arc::new(Graph::new(root));

    let app = Router::new()
        .route("/path", get(get_path))
        .route("/nodes", get(get_nodes))
        .route("/graph", get(get_graph))
        .layer(Extension(graph.clone())); // each connection (thread) gets its own clone of the graph

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    serve(listener, app).await.unwrap();
}

async fn get_path(
    Extension(graph): Extension<Arc<Graph>>,
    Query(params): Query<HashMap<String, String>>
) -> Json<PathResponse> {
    let start: i64 = params["start"].parse().unwrap();
    let end: i64 = params["end"].parse().unwrap();
    let search = params["search"].as_str();

    let path = match search {
        "astar" => astar(&graph, start, end),
        "dijkstras" => dijkstras(&graph, start, end),
        "dfs" => dfs(&graph, start, end),
        "bfs_pm" => bfs(&graph, start, end, "parent_map"),
        "bfs_pt" => bfs(&graph, start, end, "path_tracker"),
        _ => None,
    }.unwrap_or_default();

    Json(PathResponse { nodes: path })
}

async fn get_nodes(
    Extension(graph): Extension<Arc<Graph>>
) -> Json<Vec<i64>> {
    let ids = graph.nodes.keys().cloned().collect::<Vec<i64>>();
    Json(ids)
}

async fn get_graph(
    Extension(graph): Extension<Arc<Graph>>
) -> Json<GraphResponse> {
    Json(
        GraphResponse {
            nodes: graph.nodes.clone(),
            edges: graph.edges.clone(),
        }   
    )
}