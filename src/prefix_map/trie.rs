//! Byte trie over namespace IRIs: longest-prefix lookup in O(IRI length),
//! independent of the number of declared prefixes.

/// Index of a binding in the map's declaration-ordered entries.
pub(super) type BindingIndex = u32;

#[derive(Debug, Clone, Default)]
struct TrieNode {
    // bounded: at most 256 edges, one per distinct next byte.
    edges: Vec<(u8, u32)>,
    // bounded: the bindings declared for exactly this namespace.
    bindings: Vec<BindingIndex>,
}

impl TrieNode {
    fn child(&self, byte: u8) -> Option<u32> {
        self.edges
            .binary_search_by_key(&byte, |(b, _)| *b)
            .ok()
            .map(|i| self.edges[i].1)
    }
}

/// The namespace trie.
#[derive(Debug, Clone)]
pub(super) struct NamespaceTrie {
    // bounded: total node count ≤ sum of declared namespace lengths + 1.
    nodes: Vec<TrieNode>,
}

impl Default for NamespaceTrie {
    fn default() -> Self {
        Self {
            nodes: vec![TrieNode::default()],
        }
    }
}

impl NamespaceTrie {
    pub(super) fn insert(&mut self, key: &str, binding: BindingIndex) {
        let mut node = 0usize;
        for &byte in key.as_bytes() {
            node = match self.nodes[node].child(byte) {
                Some(next) => next as usize,
                None => self.push_child(node, byte),
            };
        }
        let slot = &mut self.nodes[node].bindings;
        if let Err(at) = slot.binary_search(&binding) {
            slot.insert(at, binding);
        }
    }

    pub(super) fn remove(&mut self, key: &str, binding: BindingIndex) {
        if let Some(node) = self.find(key) {
            self.nodes[node].bindings.retain(|b| *b != binding);
        }
    }

    /// The deepest namespace that is a prefix of `iri` and no longer
    /// than `limit` bytes, with its bindings in declaration order.
    pub(super) fn deepest(&self, iri: &str, limit: usize) -> Option<(usize, &[BindingIndex])> {
        let mut node = &self.nodes[0];
        let mut best = (!node.bindings.is_empty()).then_some((0, node.bindings.as_slice()));
        for (depth, &byte) in iri.as_bytes().iter().take(limit).enumerate() {
            let Some(next) = node.child(byte) else { break };
            node = &self.nodes[next as usize];
            if !node.bindings.is_empty() {
                best = Some((depth + 1, node.bindings.as_slice()));
            }
        }
        best
    }

    fn find(&self, key: &str) -> Option<usize> {
        let mut node = 0usize;
        for &byte in key.as_bytes() {
            node = self.nodes[node].child(byte)? as usize;
        }
        Some(node)
    }

    fn push_child(&mut self, parent: usize, byte: u8) -> usize {
        let index = self.nodes.len();
        self.nodes.push(TrieNode::default());
        let id = u32::try_from(index).expect("trie node count fits in u32");
        let edges = &mut self.nodes[parent].edges;
        let at = edges.binary_search_by_key(&byte, |(b, _)| *b).unwrap_err();
        edges.insert(at, (byte, id));
        index
    }
}
