//! The cross product of 3D vectors, in any (possibly skewed) space.

use super::{op, Space, Vector};

impl<S: Space<3>> Vector<S, 3> {
    /// The cross product `self × rhs`, measured with the metric of `S`.
    ///
    /// The result is perpendicular to both inputs (in the metric of `S`), its
    /// length is the area of the parallelogram they span, and its direction
    /// follows the handedness of `S`: `X × Y` points to the `Z` side of the
    /// plane spanned by `X` and `Y`. In a left-handed space (`BASIS` has a
    /// negative determinant) the result is therefore the negative of the
    /// right-handed geometric cross product. [`Rotation3D`](crate::Rotation3D)
    /// differs: it always follows the right-hand rule in the reference frame.
    ///
    /// In a skewed basis this is not the textbook
    /// component formula: that is corrected by `√det G · G⁻¹`, with `G` the
    /// Gram matrix of `S`. For the hex axes, `q × r` points straight up with
    /// length `√3/2`.
    #[must_use]
    pub fn cross(&self, rhs: &Self) -> Self {
        let res = simple_cross(self, rhs);
        if S::IS_ORTHONORMAL {
            res
        } else {
            let g_inv = const {
                match S::GRAM_MATRIX.inverse() {
                    Some(m) => m,
                    None => panic!("Gram matrix is not invertible."),
                }
            };
            let volume_factor = const { op::const_sqrt(S::GRAM_MATRIX.det()) };
            let gw = op::dot(g_inv.as_ref(), res.to_matrix().as_ref());
            volume_factor * Vector::from(gw)
        }
    }
}

/// The textbook component formula, correct as is only in an orthonormal basis.
#[inline]
#[must_use = "Computed output."]
fn simple_cross<S: Space<3>>(u: &Vector<S, 3>, v: &Vector<S, 3>) -> Vector<S, 3> {
    let x = u.y() * v.z() - u.z() * v.y();
    let y = u.z() * v.x() - u.x() * v.z();
    let z = u.x() * v.y() - u.y() * v.x();

    Vector::<S, 3>::new(x, y, z)
}

#[cfg(test)]
mod tests;
