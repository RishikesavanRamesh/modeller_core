use crate::graphs::graph::Graph;


struct WaypointNode {
    x: f32,
    y: f32,
}

struct WaypointEdge {
    distance: f32,
}

type WaypointGraph = Graph<WaypointNode, WaypointEdge>;