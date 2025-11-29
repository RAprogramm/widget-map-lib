/// Marker clustering algorithm (Supercluster implementation).
///
/// Implements hierarchical point clustering for efficient display
/// of large marker datasets at different zoom levels.
use std::f64::consts::PI;

use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

use super::tree::{IndexedPoint, KdTree};
use crate::geometry::LatLng;

/// Default cluster radius in pixels.
pub const DEFAULT_RADIUS: f64 = 40.0;

/// Default maximum zoom for clustering.
pub const DEFAULT_MAX_ZOOM: u8 = 16;

/// Default minimum points required to form a cluster.
pub const DEFAULT_MIN_POINTS: usize = 2;

/// Cluster configuration options.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[wasm_bindgen]
pub struct ClusterOptions {
    /// Cluster radius in pixels.
    pub radius: f64,
    /// Maximum zoom level for clustering (clusters are disabled above this).
    pub max_zoom: u8,
    /// Minimum zoom level.
    pub min_zoom: u8,
    /// Minimum points to form a cluster.
    pub min_points: usize,
    /// Extent of the tile (for internal calculations).
    pub extent: f64,
    /// Node size for the KD-tree.
    pub node_size: usize
}

#[wasm_bindgen]
impl ClusterOptions {
    /// Creates default cluster options.
    #[wasm_bindgen(constructor)]
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the cluster radius.
    #[must_use]
    pub fn with_radius(mut self, radius: f64) -> Self {
        self.radius = radius;
        self
    }

    /// Sets the maximum zoom level for clustering.
    #[must_use]
    pub fn with_max_zoom(mut self, max_zoom: u8) -> Self {
        self.max_zoom = max_zoom;
        self
    }

    /// Sets the minimum points to form a cluster.
    #[must_use]
    pub fn with_min_points(mut self, min_points: usize) -> Self {
        self.min_points = min_points;
        self
    }
}

impl Default for ClusterOptions {
    fn default() -> Self {
        Self {
            radius:     DEFAULT_RADIUS,
            max_zoom:   DEFAULT_MAX_ZOOM,
            min_zoom:   0,
            min_points: DEFAULT_MIN_POINTS,
            extent:     512.0,
            node_size:  64
        }
    }
}

/// Represents either an individual point or a cluster of points.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClusterPoint {
    /// X coordinate in [0, 1] space.
    pub x: f64,
    /// Y coordinate in [0, 1] space.
    pub y: f64,
    /// Zoom level at which this cluster was created.
    pub zoom: u8,
    /// Original point index (if single point) or cluster ID (if cluster).
    pub id: usize,
    /// Number of points in this cluster (1 for individual points).
    pub point_count: usize,
    /// Whether this is a cluster.
    pub is_cluster: bool,
    /// Index of parent cluster at the next zoom level (if any).
    pub parent_id: Option<usize>
}

impl ClusterPoint {
    /// Creates a new point entry.
    fn new_point(x: f64, y: f64, index: usize) -> Self {
        Self {
            x,
            y,
            zoom: u8::MAX,
            id: index,
            point_count: 1,
            is_cluster: false,
            parent_id: None
        }
    }

    /// Creates a new cluster entry.
    fn new_cluster(x: f64, y: f64, zoom: u8, id: usize, count: usize) -> Self {
        Self {
            x,
            y,
            zoom,
            id,
            point_count: count,
            is_cluster: true,
            parent_id: None
        }
    }

    /// Converts cluster coordinates to geographic.
    #[must_use]
    pub fn to_latlng(&self) -> LatLng {
        let lng = (self.x - 0.5) * 360.0;
        let y2 = (180.0 - self.y * 360.0) * PI / 180.0;
        let lat = 360.0 * (y2.exp()).atan() / PI - 90.0;
        LatLng::new(lat, lng)
    }
}

/// Hierarchical point clustering engine.
///
/// Builds a multi-level cluster tree from input points for
/// efficient querying at different zoom levels.
///
/// # Algorithm
///
/// Uses the Supercluster algorithm:
/// 1. Convert points to normalized [0,1] coordinates
/// 2. For each zoom level from max to min:
///    - Build KD-tree from current points
///    - Find nearby points within radius
///    - Merge into clusters
///    - Pass clusters to next zoom level
///
/// # Examples
///
/// ```
/// use widget_map_core::cluster::{Clusterer, ClusterOptions};
/// use widget_map_core::geometry::LatLng;
///
/// let options = ClusterOptions::new();
/// let mut clusterer = Clusterer::new(options);
///
/// let points = vec![
///     LatLng::new(55.75, 37.62),
///     LatLng::new(55.76, 37.63),
/// ];
/// clusterer.load(&points);
/// ```
pub struct Clusterer {
    options:  ClusterOptions,
    trees:    Vec<KdTree>,
    points:   Vec<Vec<ClusterPoint>>,
    num_points: usize
}

impl Clusterer {
    /// Creates a new clusterer with the given options.
    ///
    /// # Arguments
    ///
    /// * `options` - Clustering configuration
    #[must_use]
    pub fn new(options: ClusterOptions) -> Self {
        let num_levels = (options.max_zoom - options.min_zoom + 1) as usize;
        Self {
            options,
            trees: Vec::with_capacity(num_levels),
            points: Vec::with_capacity(num_levels),
            num_points: 0
        }
    }

    /// Loads points and builds the cluster hierarchy.
    ///
    /// # Arguments
    ///
    /// * `points` - Geographic points to cluster
    pub fn load(&mut self, points: &[LatLng]) {
        self.num_points = points.len();
        if points.is_empty() {
            return;
        }

        self.trees.clear();
        self.points.clear();

        let mut data: Vec<ClusterPoint> = points
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let x = Self::lng_to_x(p.lng());
                let y = Self::lat_to_y(p.lat());
                ClusterPoint::new_point(x, y, i)
            })
            .collect();

        for zoom in (self.options.min_zoom..=self.options.max_zoom).rev() {
            let (clustered, tree) = self.cluster_at_zoom(&data, zoom);
            self.points.push(data);
            self.trees.push(tree);
            data = clustered;
        }

        self.points.push(data.clone());
        self.trees.push(self.build_tree(&data));
    }

    /// Returns clusters within the given bounding box at the specified zoom.
    ///
    /// # Arguments
    ///
    /// * `min_lng` - Minimum longitude
    /// * `min_lat` - Minimum latitude
    /// * `max_lng` - Maximum longitude
    /// * `max_lat` - Maximum latitude
    /// * `zoom` - Zoom level
    ///
    /// # Returns
    ///
    /// Vector of cluster points visible in the region.
    pub fn get_clusters(
        &self,
        min_lng: f64,
        min_lat: f64,
        max_lng: f64,
        max_lat: f64,
        zoom: u8
    ) -> Vec<ClusterPoint> {
        let min_x = Self::lng_to_x(min_lng);
        let min_y = Self::lat_to_y(max_lat);
        let max_x = Self::lng_to_x(max_lng);
        let max_y = Self::lat_to_y(min_lat);

        let tree_index = self.get_tree_index(zoom);
        if tree_index >= self.trees.len() {
            return vec![];
        }

        let tree = &self.trees[tree_index];
        let points = &self.points[tree_index];

        let indices = tree.range(min_x, min_y, max_x, max_y);

        indices.into_iter().filter_map(|i| points.get(i).cloned()).collect()
    }

    /// Returns the original point index for a cluster point.
    ///
    /// # Arguments
    ///
    /// * `cluster` - Cluster point
    ///
    /// # Returns
    ///
    /// Original point indices if not a cluster.
    #[must_use]
    pub fn get_leaves(&self, cluster: &ClusterPoint) -> Vec<usize> {
        if !cluster.is_cluster {
            return vec![cluster.id];
        }

        let mut result = Vec::new();
        self.collect_leaves(cluster, &mut result);
        result
    }

    /// Returns the expansion zoom level for a cluster.
    ///
    /// This is the zoom level at which the cluster would split.
    ///
    /// # Arguments
    ///
    /// * `cluster_id` - Cluster ID
    ///
    /// # Returns
    ///
    /// Zoom level for expansion.
    #[must_use]
    pub fn get_cluster_expansion_zoom(&self, cluster_id: usize) -> u8 {
        for (i, points) in self.points.iter().enumerate() {
            for p in points {
                if p.is_cluster && p.id == cluster_id {
                    let zoom = self.options.max_zoom - i as u8;
                    if p.point_count < self.options.min_points {
                        return zoom;
                    }
                }
            }
        }
        self.options.max_zoom
    }

    /// Returns the number of original points.
    #[must_use]
    pub fn point_count(&self) -> usize {
        self.num_points
    }

    /// Clusters points at a specific zoom level.
    fn cluster_at_zoom(&self, data: &[ClusterPoint], zoom: u8) -> (Vec<ClusterPoint>, KdTree) {
        let tree = self.build_tree(data);
        let r = self.options.radius / (self.options.extent * 2f64.powi(i32::from(zoom)));

        let mut clustered = Vec::new();
        let mut visited = vec![false; data.len()];
        let mut cluster_id = self.num_points;

        for (i, point) in data.iter().enumerate() {
            if visited[i] {
                continue;
            }

            let neighbors = tree.within(point.x, point.y, r);
            let mut num_points = point.point_count;
            let mut wx = point.x * num_points as f64;
            let mut wy = point.y * num_points as f64;

            let neighbor_indices: Vec<_> = neighbors
                .into_iter()
                .filter(|&j| {
                    if j == i || visited[j] {
                        return false;
                    }
                    true
                })
                .collect();

            if num_points + neighbor_indices.len() < self.options.min_points {
                clustered.push(point.clone());
                visited[i] = true;
                continue;
            }

            for &j in &neighbor_indices {
                let neighbor = &data[j];
                let count = neighbor.point_count;
                wx += neighbor.x * count as f64;
                wy += neighbor.y * count as f64;
                num_points += count;
                visited[j] = true;
            }

            visited[i] = true;

            if num_points > 1 {
                let cluster = ClusterPoint::new_cluster(
                    wx / num_points as f64,
                    wy / num_points as f64,
                    zoom,
                    cluster_id,
                    num_points
                );
                cluster_id += 1;
                clustered.push(cluster);
            } else {
                clustered.push(point.clone());
            }
        }

        (clustered, tree)
    }

    /// Builds a KD-tree from cluster points.
    fn build_tree(&self, data: &[ClusterPoint]) -> KdTree {
        let indexed: Vec<_> =
            data.iter().enumerate().map(|(i, p)| IndexedPoint::new(p.x, p.y, i)).collect();
        KdTree::new(indexed, self.options.node_size)
    }

    /// Gets the tree index for a zoom level.
    fn get_tree_index(&self, zoom: u8) -> usize {
        let zoom = zoom.clamp(self.options.min_zoom, self.options.max_zoom);
        (self.options.max_zoom - zoom) as usize
    }

    /// Recursively collects leaf point indices from a cluster.
    fn collect_leaves(&self, cluster: &ClusterPoint, result: &mut Vec<usize>) {
        if !cluster.is_cluster {
            result.push(cluster.id);
            return;
        }

        let tree_index = self.get_tree_index(cluster.zoom);
        if tree_index >= self.trees.len() || tree_index == 0 {
            return;
        }

        let tree = &self.trees[tree_index - 1];
        let points = &self.points[tree_index - 1];
        let r = self.options.radius / (self.options.extent * 2f64.powi(i32::from(cluster.zoom)));

        let neighbors = tree.within(cluster.x, cluster.y, r);
        for i in neighbors {
            if let Some(p) = points.get(i) {
                if p.is_cluster {
                    self.collect_leaves(p, result);
                } else {
                    result.push(p.id);
                }
            }
        }
    }

    /// Converts longitude to normalized X coordinate [0, 1].
    #[inline]
    fn lng_to_x(lng: f64) -> f64 {
        lng / 360.0 + 0.5
    }

    /// Converts latitude to normalized Y coordinate [0, 1].
    #[inline]
    fn lat_to_y(lat: f64) -> f64 {
        let sin_lat = (lat * PI / 180.0).sin();
        let y = 0.5 - 0.25 * ((1.0 + sin_lat) / (1.0 - sin_lat)).ln() / PI;
        y.clamp(0.0, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_clusterer() {
        let options = ClusterOptions::new();
        let mut clusterer = Clusterer::new(options);
        clusterer.load(&[]);

        let clusters = clusterer.get_clusters(-180.0, -90.0, 180.0, 90.0, 10);
        assert!(clusters.is_empty());
    }

    #[test]
    fn single_point() {
        let options = ClusterOptions::new();
        let mut clusterer = Clusterer::new(options);
        clusterer.load(&[LatLng::new(55.75, 37.62)]);

        let clusters = clusterer.get_clusters(-180.0, -90.0, 180.0, 90.0, 10);
        assert_eq!(clusters.len(), 1);
        assert!(!clusters[0].is_cluster);
    }

    #[test]
    fn nearby_points_cluster() {
        let options = ClusterOptions::new().with_radius(100.0);
        let mut clusterer = Clusterer::new(options);

        let points = vec![
            LatLng::new(55.750, 37.620),
            LatLng::new(55.751, 37.621),
            LatLng::new(55.752, 37.622)
        ];
        clusterer.load(&points);

        let clusters = clusterer.get_clusters(37.0, 55.0, 38.0, 56.0, 5);
        assert!(clusters.iter().any(|c| c.is_cluster && c.point_count > 1));
    }

    #[test]
    fn far_points_dont_cluster() {
        let options = ClusterOptions::new().with_radius(10.0);
        let mut clusterer = Clusterer::new(options);

        let points = vec![LatLng::new(55.75, 37.62), LatLng::new(59.93, 30.33)];
        clusterer.load(&points);

        let clusters = clusterer.get_clusters(-180.0, -90.0, 180.0, 90.0, 10);
        assert_eq!(clusters.len(), 2);
        assert!(clusters.iter().all(|c| !c.is_cluster));
    }

    #[test]
    fn cluster_to_latlng() {
        let point = ClusterPoint::new_point(0.5, 0.5, 0);
        let latlng = point.to_latlng();
        assert!((latlng.lng()).abs() < 0.01);
        assert!((latlng.lat()).abs() < 0.01);
    }

    #[test]
    fn get_leaves() {
        let options = ClusterOptions::new();
        let mut clusterer = Clusterer::new(options);

        let points = vec![
            LatLng::new(55.750, 37.620),
            LatLng::new(55.751, 37.621)
        ];
        clusterer.load(&points);

        let clusters = clusterer.get_clusters(-180.0, -90.0, 180.0, 90.0, 0);
        for c in &clusters {
            let leaves = clusterer.get_leaves(c);
            assert!(!leaves.is_empty());
        }
    }
}
