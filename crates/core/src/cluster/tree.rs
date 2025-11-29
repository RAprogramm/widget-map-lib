/// KD-tree implementation for spatial indexing.
///
/// Provides efficient nearest-neighbor and range queries for
/// 2D point data used in marker clustering.

/// A point in 2D space with associated data index.
#[derive(Debug, Clone, Copy)]
pub struct IndexedPoint {
    /// X coordinate (longitude projected to [0, 1]).
    pub x: f64,
    /// Y coordinate (latitude projected to [0, 1]).
    pub y: f64,
    /// Index into the original data array.
    pub index: usize
}

impl IndexedPoint {
    /// Creates a new indexed point.
    #[must_use]
    pub fn new(x: f64, y: f64, index: usize) -> Self {
        Self { x, y, index }
    }

    /// Calculates squared distance to another point.
    #[inline]
    #[must_use]
    pub fn distance_sq(&self, other: &Self) -> f64 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        dx * dx + dy * dy
    }
}

/// KD-tree for efficient spatial queries.
///
/// Organizes points in a binary tree structure for fast
/// range and nearest-neighbor queries in 2D space.
pub struct KdTree {
    points:    Vec<IndexedPoint>,
    node_size: usize
}

impl KdTree {
    /// Creates a new KD-tree from a set of points.
    ///
    /// # Arguments
    ///
    /// * `points` - Points to index
    /// * `node_size` - Maximum points per leaf node
    ///
    /// # Examples
    ///
    /// ```
    /// use widget_map_core::cluster::tree::{KdTree, IndexedPoint};
    ///
    /// let points = vec![
    ///     IndexedPoint::new(0.5, 0.5, 0),
    ///     IndexedPoint::new(0.1, 0.1, 1),
    /// ];
    /// let tree = KdTree::new(points, 16);
    /// ```
    #[must_use]
    pub fn new(mut points: Vec<IndexedPoint>, node_size: usize) -> Self {
        let n = points.len();
        if n > 0 {
            Self::sort(&mut points, 0, n - 1, 0, node_size);
        }
        Self { points, node_size }
    }

    /// Returns the number of points in the tree.
    #[must_use]
    pub fn len(&self) -> usize {
        self.points.len()
    }

    /// Returns whether the tree is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.points.is_empty()
    }

    /// Returns all points in the tree.
    #[must_use]
    pub fn points(&self) -> &[IndexedPoint] {
        &self.points
    }

    /// Finds all points within a rectangular range.
    ///
    /// # Arguments
    ///
    /// * `min_x` - Minimum X coordinate
    /// * `min_y` - Minimum Y coordinate
    /// * `max_x` - Maximum X coordinate
    /// * `max_y` - Maximum Y coordinate
    ///
    /// # Returns
    ///
    /// Vector of indices of points within the range.
    pub fn range(&self, min_x: f64, min_y: f64, max_x: f64, max_y: f64) -> Vec<usize> {
        let mut result = Vec::new();
        if self.points.is_empty() {
            return result;
        }
        self.range_impl(&mut result, min_x, min_y, max_x, max_y, 0, self.points.len() - 1, 0);
        result
    }

    /// Finds all points within a circular radius.
    ///
    /// # Arguments
    ///
    /// * `x` - Center X coordinate
    /// * `y` - Center Y coordinate
    /// * `radius` - Search radius
    ///
    /// # Returns
    ///
    /// Vector of indices of points within the radius.
    pub fn within(&self, x: f64, y: f64, radius: f64) -> Vec<usize> {
        let mut result = Vec::new();
        if self.points.is_empty() {
            return result;
        }
        let r2 = radius * radius;
        self.within_impl(&mut result, x, y, r2, 0, self.points.len() - 1, 0);
        result
    }

    /// Recursively sorts points for KD-tree construction.
    fn sort(points: &mut [IndexedPoint], left: usize, right: usize, axis: u8, node_size: usize) {
        if right - left <= node_size {
            return;
        }

        let mid = (left + right) / 2;

        Self::select(points, mid, left, right, axis);

        Self::sort(points, left, mid.saturating_sub(1), 1 - axis, node_size);
        if mid + 1 < points.len() {
            Self::sort(points, mid + 1, right, 1 - axis, node_size);
        }
    }

    /// Floyd-Rivest selection algorithm for finding median.
    fn select(points: &mut [IndexedPoint], k: usize, mut left: usize, mut right: usize, axis: u8) {
        while right > left {
            if right - left > 600 {
                let n = (right - left + 1) as f64;
                let m = (k - left + 1) as f64;
                let z = n.ln();
                let s = 0.5 * (2.0 * z / 3.0).exp();
                let sd = 0.5 * (z * s * (n - s) / n).sqrt() * (if m - n / 2.0 < 0.0 { -1.0 } else { 1.0 });
                let new_left = (k as f64 - m * s / n + sd).max(left as f64) as usize;
                let new_right = (k as f64 + (n - m) * s / n + sd).min(right as f64) as usize;
                Self::select(points, k, new_left, new_right, axis);
            }

            let t = Self::coord(&points[k], axis);
            let mut i = left;
            let mut j = right;

            points.swap(left, k);
            if Self::coord(&points[right], axis) > t {
                points.swap(left, right);
            }

            while i < j {
                points.swap(i, j);
                i += 1;
                j -= 1;
                while Self::coord(&points[i], axis) < t {
                    i += 1;
                }
                while Self::coord(&points[j], axis) > t {
                    j -= 1;
                }
            }

            if Self::coord(&points[left], axis) == t {
                points.swap(left, j);
            } else {
                j += 1;
                points.swap(j, right);
            }

            if j <= k {
                left = j + 1;
            }
            if k <= j {
                right = j.saturating_sub(1);
            }
        }
    }

    /// Gets the coordinate value for the given axis.
    #[inline]
    fn coord(point: &IndexedPoint, axis: u8) -> f64 {
        if axis == 0 { point.x } else { point.y }
    }

    /// Recursive range search implementation.
    fn range_impl(
        &self,
        result: &mut Vec<usize>,
        min_x: f64,
        min_y: f64,
        max_x: f64,
        max_y: f64,
        left: usize,
        right: usize,
        axis: u8
    ) {
        if right < left {
            return;
        }

        if right - left <= self.node_size {
            for i in left..=right {
                let p = &self.points[i];
                if p.x >= min_x && p.x <= max_x && p.y >= min_y && p.y <= max_y {
                    result.push(p.index);
                }
            }
            return;
        }

        let mid = (left + right) / 2;
        let p = &self.points[mid];

        if p.x >= min_x && p.x <= max_x && p.y >= min_y && p.y <= max_y {
            result.push(p.index);
        }

        let val = Self::coord(p, axis);
        let min_val = if axis == 0 { min_x } else { min_y };
        let max_val = if axis == 0 { max_x } else { max_y };

        if min_val <= val && mid > 0 {
            self.range_impl(result, min_x, min_y, max_x, max_y, left, mid - 1, 1 - axis);
        }
        if max_val >= val && mid + 1 <= right {
            self.range_impl(result, min_x, min_y, max_x, max_y, mid + 1, right, 1 - axis);
        }
    }

    /// Recursive within-radius search implementation.
    fn within_impl(
        &self,
        result: &mut Vec<usize>,
        qx: f64,
        qy: f64,
        r2: f64,
        left: usize,
        right: usize,
        axis: u8
    ) {
        if right < left {
            return;
        }

        if right - left <= self.node_size {
            for i in left..=right {
                let p = &self.points[i];
                let dx = p.x - qx;
                let dy = p.y - qy;
                if dx * dx + dy * dy <= r2 {
                    result.push(p.index);
                }
            }
            return;
        }

        let mid = (left + right) / 2;
        let p = &self.points[mid];

        let dx = p.x - qx;
        let dy = p.y - qy;
        if dx * dx + dy * dy <= r2 {
            result.push(p.index);
        }

        let val = Self::coord(p, axis);
        let q_val = if axis == 0 { qx } else { qy };
        let diff = q_val - val;

        if diff - r2.sqrt() <= 0.0 && mid > 0 {
            self.within_impl(result, qx, qy, r2, left, mid - 1, 1 - axis);
        }
        if diff + r2.sqrt() >= 0.0 && mid + 1 <= right {
            self.within_impl(result, qx, qy, r2, mid + 1, right, 1 - axis);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_tree() {
        let tree = KdTree::new(vec![], 16);
        assert!(tree.is_empty());
        assert!(tree.range(0.0, 0.0, 1.0, 1.0).is_empty());
    }

    #[test]
    fn single_point() {
        let points = vec![IndexedPoint::new(0.5, 0.5, 0)];
        let tree = KdTree::new(points, 16);

        let result = tree.range(0.0, 0.0, 1.0, 1.0);
        assert_eq!(result.len(), 1);
        assert_eq!(result[0], 0);
    }

    #[test]
    fn range_query() {
        let points = vec![
            IndexedPoint::new(0.1, 0.1, 0),
            IndexedPoint::new(0.5, 0.5, 1),
            IndexedPoint::new(0.9, 0.9, 2)
        ];
        let tree = KdTree::new(points, 16);

        let result = tree.range(0.0, 0.0, 0.6, 0.6);
        assert_eq!(result.len(), 2);
    }

    #[test]
    fn within_query() {
        let points = vec![
            IndexedPoint::new(0.5, 0.5, 0),
            IndexedPoint::new(0.51, 0.51, 1),
            IndexedPoint::new(0.9, 0.9, 2)
        ];
        let tree = KdTree::new(points, 16);

        let result = tree.within(0.5, 0.5, 0.1);
        assert_eq!(result.len(), 2);
    }

    #[test]
    fn many_points() {
        let points: Vec<_> =
            (0..1000).map(|i| IndexedPoint::new((i as f64) / 1000.0, (i as f64) / 1000.0, i)).collect();
        let tree = KdTree::new(points, 16);

        assert_eq!(tree.len(), 1000);

        let result = tree.range(0.0, 0.0, 0.1, 0.1);
        assert!(!result.is_empty());
    }
}
