//! Rust port of DDNet's fixed Huffman tree (engine/shared/huffman.cpp).
use anyhow::{Result, bail, ensure};
use std::sync::LazyLock;

#[rustfmt::skip]
const FREQ: [u32; 257] = [
    1 << 30, 4545, 2657, 431, 1950, 919, 444, 482, 2244, 617, 838, 542, 715, 1814, 304, 240,
    754, 212, 647, 186, 283, 131, 146, 166, 543, 164, 167, 136, 179, 859, 363, 113, 157, 154,
    204, 108, 137, 180, 202, 176, 872, 404, 168, 134, 151, 111, 113, 109, 120, 126, 129, 100,
    41, 20, 16, 22, 18, 18, 17, 19, 16, 37, 13, 21, 362, 166, 99, 78, 95, 88, 81, 70, 83, 284,
    91, 187, 77, 68, 52, 68, 59, 66, 61, 638, 71, 157, 50, 46, 69, 43, 11, 24, 13, 19, 10, 12,
    12, 20, 14, 9, 20, 20, 10, 10, 15, 15, 12, 12, 7, 19, 15, 14, 13, 18, 35, 19, 17, 14, 8, 5,
    15, 17, 9, 15, 14, 18, 8, 10, 2173, 134, 157, 68, 188, 60, 170, 60, 194, 62, 175, 71, 148,
    67, 167, 78, 211, 67, 156, 69, 1674, 90, 174, 53, 147, 89, 181, 51, 174, 63, 163, 80, 167,
    94, 128, 122, 223, 153, 218, 77, 200, 110, 190, 73, 174, 69, 145, 66, 277, 143, 141, 60,
    136, 53, 180, 57, 142, 57, 158, 61, 166, 112, 152, 92, 26, 22, 21, 28, 20, 26, 30, 21, 32,
    27, 20, 17, 23, 21, 30, 22, 22, 21, 27, 25, 17, 27, 23, 18, 39, 26, 15, 21, 12, 18, 18, 27,
    20, 18, 15, 19, 11, 17, 33, 12, 18, 15, 19, 18, 16, 26, 17, 18, 9, 10, 25, 22, 22, 17, 20,
    16, 6, 16, 15, 20, 14, 18, 24, 335, 1,
];
const EOF: usize = 256;
struct Tree {
    children: Vec<[usize; 2]>,
    codes: [(u32, u32); 257],
}
static TREE: LazyLock<Tree> = LazyLock::new(|| {
    let mut nodes: Vec<_> = FREQ.into_iter().enumerate().collect();
    let mut tree = Tree {
        children: vec![[0, 0]; 257],
        codes: [(0, 0); 257],
    };
    while nodes.len() > 1 {
        // Equal frequencies must retain their relative order.
        nodes.sort_by_key(|&(_, freq)| std::cmp::Reverse(freq));
        let (a, x) = nodes.pop().unwrap();
        let (b, y) = nodes.pop().unwrap();
        nodes.push((tree.children.len(), x + y));
        tree.children.push([a, b]);
    }
    fn visit(t: &mut Tree, node: usize, code: u32, depth: u32) {
        if node <= EOF {
            t.codes[node] = (code, depth);
        } else {
            let [a, b] = t.children[node];
            visit(t, a, code, depth + 1);
            visit(t, b, code | (1 << depth), depth + 1);
        }
    }
    visit(&mut tree, nodes[0].0, 0, 0);
    tree
});

pub fn compress(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let (mut bits, mut n) = (0u64, 0);
    for sym in data.iter().map(|&x| x as usize).chain([EOF]) {
        let (code, len) = TREE.codes[sym];
        bits |= u64::from(code) << n;
        n += len;
        while n >= 8 {
            out.push(bits as u8);
            bits >>= 8;
            n -= 8;
        }
    }
    if n > 0 {
        out.push(bits as u8);
    }
    out
}

pub fn decompress(data: &[u8]) -> Result<Vec<u8>> {
    decompress_limited(data, 1397)
}
pub(crate) fn decompress_limited(data: &[u8], limit: usize) -> Result<Vec<u8>> {
    let tree = &*TREE;
    let root = tree.children.len() - 1;
    let mut node = root;
    let mut out = Vec::new();
    for &byte in data {
        for shift in 0..8 {
            node = tree.children[node][((byte >> shift) & 1) as usize];
            if node == EOF {
                return Ok(out);
            }
            if node < EOF {
                ensure!(out.len() < limit, "oversized Huffman packet");
                out.push(node as u8);
                node = root;
            }
        }
    }
    bail!("missing Huffman terminator")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_symbols_and_limits() {
        for data in [vec![], (0..=255).collect(), vec![0; 1397]] {
            let bytes = compress(&data);
            assert_eq!(decompress(&bytes).unwrap(), data);
            assert!(decompress(&bytes[..bytes.len() - 1]).is_err());
        }
        assert!(decompress(&compress(&[0; 1398])).is_err());
    }
}
