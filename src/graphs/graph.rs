use slotmap::{SlotMap, new_key_type};

new_key_type! { pub struct NodeKey; }

/// Graph container
pub struct Graph<N, E> {
    nodes: SlotMap<NodeKey, Node<N, E>>,
}

/// Node with adjacency lists
pub struct Node<N, E> {
    pub props: N,

    /// edges leaving this node
    pub outgoing: Vec<(NodeKey, E)>,

    /// edges entering this node
    pub incoming: Vec<(NodeKey, E)>,
}

impl<N, E: Clone> Graph<N, E> {

    pub fn new() -> Self {
        Self {
            nodes: SlotMap::with_key(),
        }
    }

    /// create node
    pub fn add_node(&mut self, props: N) -> NodeKey {

        self.nodes.insert(Node {
            props,
            outgoing: Vec::new(),
            incoming: Vec::new(),
        })
    }

    /// directed edge
    pub fn add_edge(&mut self, from: NodeKey, to: NodeKey, props: E) {

        self.nodes[from].outgoing.push((to, props.clone()));
        self.nodes[to].incoming.push((from, props));
    }

    /// undirected edge
    pub fn add_undirected_edge(&mut self, a: NodeKey, b: NodeKey, props: E) {

        self.add_edge(a, b, props.clone());
        self.add_edge(b, a, props);
    }

    /// outgoing neighbors
    pub fn neighbors(&self, node: NodeKey) -> &[(NodeKey, E)] {
        &self.nodes[node].outgoing
    }

    /// incoming neighbors
    pub fn incoming(&self, node: NodeKey) -> &[(NodeKey, E)] {
        &self.nodes[node].incoming
    }

    /// access node properties
    pub fn node_props(&self, node: NodeKey) -> &N {
        &self.nodes[node].props
    }

    pub fn node_props_mut(&mut self, node: NodeKey) -> &mut N {
        &mut self.nodes[node].props
    }

    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    pub fn edge_count(&self) -> usize {
        self.nodes.values().map(|n| n.outgoing.len()).sum()
    }

    pub fn has_edge(&self, from: NodeKey, to: NodeKey) -> bool {
        self.nodes[from].outgoing.iter().any(|(n, _)| *n == to)
    }

}



#[cfg(test)]
mod tests {

    use super::*;

    #[derive(Debug, Clone, PartialEq)]
    struct TestNode {
        name: &'static str,
    }

    #[derive(Debug, Clone, PartialEq)]
    struct TestEdge {
        weight: i32,
    }

    #[test]
    fn test_add_nodes() {
        let mut g: Graph<TestNode, TestEdge> = Graph::new();

        let a = g.add_node(TestNode { name: "A" });
        let b = g.add_node(TestNode { name: "B" });

        assert_eq!(g.node_count(), 2);

        assert_eq!(g.node_props(a).name, "A");
        assert_eq!(g.node_props(b).name, "B");
    }

    #[test]
    fn test_directed_edge() {
        let mut g: Graph<TestNode, TestEdge> = Graph::new();

        let a = g.add_node(TestNode { name: "A" });
        let b = g.add_node(TestNode { name: "B" });

        g.add_edge(a, b, TestEdge { weight: 5 });

        assert_eq!(g.edge_count(), 1);

        let neighbors = g.neighbors(a);

        assert_eq!(neighbors.len(), 1);
        assert_eq!(neighbors[0].0, b);
        assert_eq!(neighbors[0].1.weight, 5);

        let incoming = g.incoming(b);

        assert_eq!(incoming.len(), 1);
        assert_eq!(incoming[0].0, a);
    }

    #[test]
    fn test_undirected_edge() {
        let mut g: Graph<TestNode, TestEdge> = Graph::new();

        let a = g.add_node(TestNode { name: "A" });
        let b = g.add_node(TestNode { name: "B" });

        g.add_undirected_edge(a, b, TestEdge { weight: 10 });

        assert_eq!(g.edge_count(), 2);

        assert_eq!(g.neighbors(a).len(), 1);
        assert_eq!(g.neighbors(b).len(), 1);

        assert_eq!(g.neighbors(a)[0].0, b);
        assert_eq!(g.neighbors(b)[0].0, a);
    }

    #[test]
    fn test_node_props_mutation() {
        let mut g: Graph<TestNode, TestEdge> = Graph::new();

        let a = g.add_node(TestNode { name: "A" });

        g.node_props_mut(a).name = "Z";

        assert_eq!(g.node_props(a).name, "Z");
    }

    #[test]
    fn test_multiple_edges() {
        let mut g: Graph<TestNode, TestEdge> = Graph::new();

        let a = g.add_node(TestNode { name: "A" });
        let b = g.add_node(TestNode { name: "B" });
        let c = g.add_node(TestNode { name: "C" });

        g.add_edge(a, b, TestEdge { weight: 1 });
        g.add_edge(a, c, TestEdge { weight: 2 });

        assert_eq!(g.neighbors(a).len(), 2);

        assert_eq!(g.neighbors(a)[0].1.weight, 1);
        assert_eq!(g.neighbors(a)[1].1.weight, 2);
    }
}


