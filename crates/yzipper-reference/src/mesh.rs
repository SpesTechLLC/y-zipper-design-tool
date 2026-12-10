use std::collections::{BTreeMap, HashMap};

use crate::{Mesh, PITCH_MM, Point, Result, SOURCE_PERIODS, Triangle};

// Bambu's original meshes contain coincident vertices on several face boundaries.
const WELD: f64 = 10_000.0;
const SEAM_HALF_WIDTH: f64 = 0.01;

impl Mesh {
    pub fn validate_indices(&self) -> Result<()> {
        if self.points.is_empty() || self.triangles.is_empty() {
            return Err("Empty source mesh.".into());
        }
        if self
            .triangles
            .iter()
            .flatten()
            .any(|&v| v as usize >= self.points.len())
        {
            return Err("Source triangle addresses a missing vertex.".into());
        }
        Ok(())
    }

    pub fn bounds(&self) -> Result<(Point, Point)> {
        let Some(&first) = self.points.first() else {
            return Err("Empty part.".into());
        };
        let (mut low, mut high) = (first, first);
        for point in &self.points {
            for axis in 0..3 {
                low[axis] = low[axis].min(point[axis]);
                high[axis] = high[axis].max(point[axis]);
            }
        }
        Ok((low, high))
    }

    pub fn translate(&mut self, delta: Point) {
        for point in &mut self.points {
            for axis in 0..3 {
                point[axis] += delta[axis];
            }
        }
    }
}

#[derive(Default)]
struct Builder {
    mesh: Mesh,
    vertices: HashMap<[i64; 3], u32>,
}

impl Builder {
    fn vertex(&mut self, point: Point) -> u32 {
        let key = point.map(|x| (x * WELD).round() as i64);
        *self.vertices.entry(key).or_insert_with(|| {
            let index = self.mesh.points.len() as u32;
            self.mesh.points.push(point);
            index
        })
    }

    fn triangle(&mut self, triangle: Triangle) {
        let [a, b, c] = triangle;
        if a != b && b != c && c != a {
            self.mesh.triangles.push(triangle);
        }
    }

    fn add(&mut self, section: &Mesh, dy: f64) -> Vec<u32> {
        let map: Vec<_> = section
            .points
            .iter()
            .map(|&[x, y, z]| self.vertex([x, y + dy, z]))
            .collect();
        for triangle in &section.triangles {
            self.triangle(triangle.map(|i| map[i as usize]));
        }
        map
    }
}

pub fn repeat(source: &Mesh, periods: u32) -> Result<Mesh> {
    let delta = i64::from(periods) - i64::from(SOURCE_PERIODS);
    let (seam, tail_seam) = if delta < 0 {
        // This phase is in the periodic region near the first end. Writing the tail
        // after it preserves both original end features even for short strips.
        (-101.1, -101.1 - delta as f64 * PITCH_MM)
    } else {
        (0.82, 0.82)
    };
    let (low, high) = source.bounds()?;
    let head = clip(source, low[1] - 1.0, seam - SEAM_HALF_WIDTH);
    let tail = clip(source, tail_seam + SEAM_HALF_WIDTH, high[1] + 1.0);
    let head_rim = rims(&head)?;
    let tail_rim = rims(&tail)?;
    let mut builder = Builder::default();
    let head_map = builder.add(&head, 0.0);
    let mut previous = remap(&head_rim, &head_map);

    if delta > 0 {
        let period = clip(
            source,
            seam + SEAM_HALF_WIDTH,
            seam + PITCH_MM - SEAM_HALF_WIDTH,
        );
        let boundary = rims(&period)?;
        let bottom = rings_at(&period, &boundary, seam + SEAM_HALF_WIDTH);
        let top = rings_at(&period, &boundary, seam + PITCH_MM - SEAM_HALF_WIDTH);
        for i in 0..delta {
            let map = builder.add(&period, i as f64 * PITCH_MM);
            stitch(&mut builder, previous, remap(&bottom, &map))?;
            previous = remap(&top, &map);
        }
    }

    let tail_map = builder.add(&tail, delta as f64 * PITCH_MM);
    stitch(&mut builder, previous, remap(&tail_rim, &tail_map))?;
    if !rims(&builder.mesh)?.is_empty() {
        return Err("The resized strip has an open seam.".into());
    }
    Ok(builder.mesh)
}

fn clip(source: &Mesh, low: f64, high: f64) -> Mesh {
    let mut builder = Builder::default();
    for indices in &source.triangles {
        let points = indices.map(|i| source.points[i as usize]);
        if points.iter().all(|p| p[1] < low) || points.iter().all(|p| p[1] > high) {
            continue;
        }
        let lower = clip_plane(&points, low, true);
        let polygon = clip_plane(&lower, high, false);
        if polygon.len() >= 3 {
            let first = builder.vertex(polygon[0]);
            for edge in polygon[1..].windows(2) {
                let v = builder.vertex(edge[0]);
                let w = builder.vertex(edge[1]);
                builder.triangle([first, v, w]);
            }
        }
    }
    builder.mesh
}

fn clip_plane(points: &[Point], y: f64, above: bool) -> Vec<Point> {
    let mut polygon = Vec::with_capacity(4);
    let Some(mut start) = points.last().copied() else {
        return polygon;
    };
    let inside = |p: Point| if above { p[1] >= y } else { p[1] <= y };
    for &end in points {
        if inside(start) != inside(end) {
            let t = (y - start[1]) / (end[1] - start[1]);
            polygon.push([
                start[0] + t * (end[0] - start[0]),
                y,
                start[2] + t * (end[2] - start[2]),
            ]);
        }
        if inside(end) {
            polygon.push(end);
        }
        start = end;
    }
    polygon
}

fn rims(mesh: &Mesh) -> Result<Vec<Vec<u32>>> {
    let mut edges: HashMap<[u32; 2], (u8, i8)> = HashMap::new();
    for &[a, b, c] in &mesh.triangles {
        for (from, to) in [(a, b), (b, c), (c, a)] {
            let (edge, sign) = if from < to {
                ([from, to], 1)
            } else {
                ([to, from], -1)
            };
            let entry = edges.entry(edge).or_default();
            entry.0 = entry.0.saturating_add(1);
            entry.1 = entry.1.saturating_add(sign);
        }
    }
    let mut next = BTreeMap::new();
    for ([a, b], (count, sign)) in edges {
        if count == 2 && sign == 0 {
            continue;
        }
        if count != 1 {
            return Err("The source mesh has a non-manifold edge.".into());
        }
        let (from, to) = if sign == 1 { (a, b) } else { (b, a) };
        if next.insert(from, to).is_some() {
            return Err("The source mesh has a branched seam.".into());
        }
    }
    let mut loops = Vec::new();
    while let Some((first, mut vertex)) = next.pop_first() {
        let mut ring = vec![first];
        while vertex != first {
            ring.push(vertex);
            vertex = next
                .remove(&vertex)
                .ok_or("The source mesh has an unclosed boundary.")?;
        }
        if ring.len() < 3 {
            return Err("The source mesh has a collapsed boundary.".into());
        }
        loops.push(ring);
    }
    Ok(loops)
}

fn rings_at(mesh: &Mesh, rings: &[Vec<u32>], y: f64) -> Vec<Vec<u32>> {
    rings
        .iter()
        .filter(|r| {
            r.iter()
                .all(|&i| (mesh.points[i as usize][1] - y).abs() < 1.0 / WELD)
        })
        .cloned()
        .collect()
}

fn remap(rings: &[Vec<u32>], ids: &[u32]) -> Vec<Vec<u32>> {
    rings
        .iter()
        .map(|ring| ring.iter().map(|&i| ids[i as usize]).collect())
        .collect()
}

fn distance(a: Point, b: Point) -> f64 {
    (a[0] - b[0]).hypot(a[2] - b[2])
}

// Match source boundary loops in the transverse plane. Advancing by normalized
// arc length retains every original boundary vertex, even where Bambu's
// tessellation subdivided the same contour differently on two teeth.
fn stitch(builder: &mut Builder, left: Vec<Vec<u32>>, mut right: Vec<Vec<u32>>) -> Result<()> {
    if left.is_empty() || left.len() != right.len() {
        return Err("The repeat cross-sections have different boundary counts.".into());
    }
    for mut a in left {
        a.reverse();
        let coordinate = |i: u32| builder.mesh.points[i as usize];
        let left_anchor = coordinate(a[0]);
        let (matched, _) = right
            .iter()
            .enumerate()
            .map(|(index, ring)| {
                let nearest = ring
                    .iter()
                    .map(|&i| distance(left_anchor, coordinate(i)))
                    .fold(f64::INFINITY, f64::min);
                (index, nearest)
            })
            .min_by(|x, y| x.1.total_cmp(&y.1))
            .ok_or("Missing matching repeat rim.")?;
        let mut b = right.remove(matched);
        let (_, i, j) = a
            .iter()
            .enumerate()
            .flat_map(|(i, &u)| {
                b.iter()
                    .enumerate()
                    .map(move |(j, &v)| (distance(coordinate(u), coordinate(v)), i, j))
            })
            .min_by(|x, y| x.0.total_cmp(&y.0))
            .ok_or("Missing seam vertices.")?;
        a.rotate_left(i);
        b.rotate_left(j);
        let pa = progress(&a, coordinate);
        let pb = progress(&b, coordinate);
        if pa[a.len()] <= 0.0 || pb[b.len()] <= 0.0 {
            return Err("A repeat cross-section collapsed.".into());
        }
        let (mut i, mut j) = (0, 0);
        while i < a.len() || j < b.len() {
            let (a0, b0) = (a[i % a.len()], b[j % b.len()]);
            if i < a.len() && (j == b.len() || pa[i + 1] / pa[a.len()] <= pb[j + 1] / pb[b.len()]) {
                i += 1;
                builder.triangle([a0, a[i % a.len()], b0]);
            } else {
                j += 1;
                builder.triangle([a0, b[j % b.len()], b0]);
            }
        }
    }
    Ok(())
}

fn progress(ring: &[u32], coordinate: impl Fn(u32) -> Point) -> Vec<f64> {
    let mut cumulative = Vec::with_capacity(ring.len() + 1);
    cumulative.push(0.0);
    for i in 0..ring.len() {
        let segment = distance(coordinate(ring[i]), coordinate(ring[(i + 1) % ring.len()]));
        cumulative.push(cumulative[i] + segment);
    }
    cumulative
}
