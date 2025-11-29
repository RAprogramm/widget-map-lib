/// Marker clustering for efficient visualization.
///
/// Implements hierarchical point clustering using the Supercluster algorithm
/// for handling large numbers of markers at different zoom levels.

mod algorithm;

/// KD-tree for spatial indexing.
pub mod tree;

pub use algorithm::{
    ClusterOptions, ClusterPoint, Clusterer, DEFAULT_MAX_ZOOM, DEFAULT_MIN_POINTS, DEFAULT_RADIUS
};
