use std::collections::{HashMap, HashSet, VecDeque};

use anyhow::{Result, bail};

pub(crate) fn part1(input: &str) -> Result<String> {
    let mesh = Mesh::from_instructions(input)?;
    let center_id = mesh
        .find_center()
        .ok_or_else(|| anyhow::anyhow!("Mesh contains no nodes"))?;

    Ok(center_id.to_string())
}

pub(crate) fn part2(input: &str) -> Result<String> {
    let mesh = Mesh::from_instructions(input)?;
    let anchors = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];
    let (x, y) = mesh.locate_node(2026, &anchors)?;

    Ok(format!("{x},{y}"))
}

type ID = u32;
type Connections = Vec<ID>;

#[derive(Debug)]
struct Mesh {
    nodes: HashMap<ID, Connections>,
}

impl Mesh {
    fn new() -> Self {
        Self {
            nodes: HashMap::new(),
        }
    }

    fn from_instructions(instructions: &str) -> Result<Self> {
        let mut mesh = Self::new();

        for line in instructions.trim().lines() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }

            let (source_str, targets_str) = line
                .split_once('-')
                .ok_or_else(|| anyhow::anyhow!("Invalid instruction line (missing '-'): {line}"))?;

            let source: ID = source_str.trim().parse()?;

            for target_str in targets_str.split(',') {
                let target_str = target_str.trim();
                if target_str.is_empty() {
                    continue;
                }
                let target: ID = target_str.parse()?;
                mesh.connect(source, target);
            }
        }

        Ok(mesh)
    }

    fn connections_of(&self, id: ID) -> Option<&Connections> {
        self.nodes.get(&id)
    }

    fn connect(&mut self, a: ID, b: ID) {
        if a == b {
            return;
        }

        let a_conns = self.nodes.entry(a).or_default();
        if !a_conns.contains(&b) {
            a_conns.push(b);
        }

        let b_conns = self.nodes.entry(b).or_default();
        if !b_conns.contains(&a) {
            b_conns.push(a);
        }
    }

    fn max_distance_from(&self, start: ID) -> usize {
        let mut dist: HashMap<ID, usize> = HashMap::new();
        let mut queue = VecDeque::new();

        dist.insert(start, 0);
        queue.push_back(start);

        let mut max_dist = 0;

        while let Some(current) = queue.pop_front() {
            let current_dist = dist[&current];
            if current_dist > max_dist {
                max_dist = current_dist;
            }

            if let Some(neighbors) = self.connections_of(current) {
                for &next in neighbors {
                    if let std::collections::hash_map::Entry::Vacant(e) = dist.entry(next) {
                        e.insert(current_dist + 1);
                        queue.push_back(next);
                    }
                }
            }
        }

        max_dist
    }

    fn find_center(&self) -> Option<ID> {
        self.nodes
            .keys()
            .copied()
            .min_by_key(|&id| (self.max_distance_from(id), id))
    }

    fn embed_grid(&self) -> Result<HashMap<ID, (i64, i64)>> {
        let (&corner, corner_neighbors) = self
            .nodes
            .iter()
            .find(|(_, neighbors)| neighbors.len() == 2)
            .ok_or_else(|| anyhow::anyhow!("No corner node (degree 2) found in mesh"))?;

        let mut coords: HashMap<ID, (i64, i64)> = HashMap::new();
        let mut occupied: HashSet<(i64, i64)> = HashSet::new();

        coords.insert(corner, (0, 0));
        occupied.insert((0, 0));

        // Walk the top border along (0, c)
        let mut prev = corner;
        let mut curr = corner_neighbors[0];
        let mut col = 1;
        loop {
            coords.insert(curr, (0, col));
            occupied.insert((0, col));
            let neighbors = &self.nodes[&curr];
            if neighbors.len() == 2 {
                break;
            }
            let next = neighbors
                .iter()
                .copied()
                .find(|&n| n != prev && self.nodes[&n].len() <= 3)
                .ok_or_else(|| anyhow::anyhow!("Failed to trace top border at node {curr}"))?;
            prev = curr;
            curr = next;
            col += 1;
        }

        // Walk the left border along (r, 0)
        prev = corner;
        curr = corner_neighbors[1];
        let mut row = 1;
        loop {
            coords.insert(curr, (row, 0));
            occupied.insert((row, 0));
            let neighbors = &self.nodes[&curr];
            if neighbors.len() == 2 {
                break;
            }
            let next = neighbors
                .iter()
                .copied()
                .find(|&n| n != prev && self.nodes[&n].len() <= 3)
                .ok_or_else(|| anyhow::anyhow!("Failed to trace left border at node {curr}"))?;
            prev = curr;
            curr = next;
            row += 1;
        }

        // Fill remaining interior/border cells row by row using top and left neighbors
        let num_rows = row + 1;
        let num_cols = col + 1;
        let mut grid_ids: HashMap<(i64, i64), ID> =
            coords.iter().map(|(&id, &pos)| (pos, id)).collect();

        for r in 1..num_rows {
            for c in 1..num_cols {
                let top_id = grid_ids[&(r - 1, c)];
                let left_id = grid_ids[&(r, c - 1)];
                let left_neighbors: HashSet<ID> = self.nodes[&left_id].iter().copied().collect();

                let &id = self.nodes[&top_id]
                    .iter()
                    .find(|&&cand| !coords.contains_key(&cand) && left_neighbors.contains(&cand))
                    .ok_or_else(|| anyhow::anyhow!("Missing grid node at ({r}, {c})"))?;

                coords.insert(id, (r, c));
                occupied.insert((r, c));
                grid_ids.insert((r, c), id);
            }
        }

        if coords.len() != self.nodes.len() {
            bail!(
                "Embedded {} nodes, but mesh has {}",
                coords.len(),
                self.nodes.len()
            );
        }

        Ok(coords)
    }

    fn locate_node(&self, target: ID, anchors: &[(ID, (i64, i64)); 3]) -> Result<(i64, i64)> {
        let grid = self.embed_grid()?;

        let (r1, c1) = *grid
            .get(&anchors[0].0)
            .ok_or_else(|| anyhow::anyhow!("Anchor {} not found", anchors[0].0))?;
        let (r2, c2) = *grid
            .get(&anchors[1].0)
            .ok_or_else(|| anyhow::anyhow!("Anchor {} not found", anchors[1].0))?;
        let (r3, c3) = *grid
            .get(&anchors[2].0)
            .ok_or_else(|| anyhow::anyhow!("Anchor {} not found", anchors[2].0))?;

        let (x1, y1) = anchors[0].1;
        let (x2, y2) = anchors[1].1;
        let (x3, y3) = anchors[2].1;

        let dr1 = r2 - r1;
        let dc1 = c2 - c1;
        let dr2 = r3 - r1;
        let dc2 = c3 - c1;

        let det = dr1 * dc2 - dr2 * dc1;
        if det == 0 {
            bail!("Anchor nodes are collinear and do not uniquely determine orientation");
        }

        let dx1 = x2 - x1;
        let dx2 = x3 - x1;
        let dy1 = y2 - y1;
        let dy2 = y3 - y1;

        let a_num = dx1 * dc2 - dx2 * dc1;
        let b_num = dr1 * dx2 - dr2 * dx1;
        let d_num = dy1 * dc2 - dy2 * dc1;
        let e_num = dr1 * dy2 - dr2 * dy1;

        if a_num % det != 0 || b_num % det != 0 || d_num % det != 0 || e_num % det != 0 {
            bail!("Anchor coordinates do not yield an integer grid transformation");
        }

        let a = a_num / det;
        let b = b_num / det;
        let d = d_num / det;
        let e = e_num / det;

        let (rt, ct) = *grid
            .get(&target)
            .ok_or_else(|| anyhow::anyhow!("Target node {target} not found"))?;

        let x = x1 + a * (rt - r1) + b * (ct - c1);
        let y = y1 + d * (rt - r1) + e * (ct - c1);

        Ok((x, y))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    #[test]
    fn test_part1() {
        assert_eq!(part1(INPUT).unwrap(), "6");
    }

    #[test]
    fn test_part2() {
        let mesh = Mesh::from_instructions(INPUT).unwrap();
        let anchors = [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))];
        assert_eq!(mesh.locate_node(7, &anchors).unwrap(), (12, 22));
    }
}
