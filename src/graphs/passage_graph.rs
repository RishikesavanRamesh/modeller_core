use crate::graphs::graph::Graph;

struct PassageNode {
    room_id: u32,
}

struct PassageEdge {
    width: f32,
}

type PassageGraph = Graph<PassageNode, PassageEdge>;