use crate::graphs::graph::Graph;


struct GridNode {
    x: i32,
    y: i32,
    occupied: bool,
}

struct GridEdge {
    cost: f32,
}

type GridGraph = Graph<GridNode, GridEdge>;