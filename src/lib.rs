//! Math - space-tagged vectors, matrices and transforms for a hex-grid world.
//!
//! A hex-grid game works in more than one coordinate system: the 120° axial hex
//! grid, a plain orthonormal world, the screen and the GPU clip space. Mixing
//! them up is the classic source of "the sprite is in the wrong place" bugs, so
//! every [`Vector`] carries its [`Space`] in its type. Adding a hex vector to a
//! screen vector does not compile; moving between spaces needs an explicit
//! [`Transform`].
//!
//! - [`Space`] describes a coordinate system by its basis. Its Gram matrix (the
//!   metric) is derived at compile time, so [`Dot`], [`Vector::length`] and
//!   [`Vector::cross`] measure true lengths and angles even on the skewed hex
//!   basis.
//! - [`Vector`] is a column vector of `f32` in one space.
//! - [`Matrix`] is a plain, untagged `M × N` matrix of `f32`.
//! - [`Transform`] is a matrix that maps vectors from one space to another.
//! - [`Rotation2D`] and [`Rotation3D`] turn vectors about the origin by a true
//!   angle, also in skewed spaces, and convert to a [`Transform`].
//! - [`Homogeneous`] marks a space whose last axis is `w`, so points
//!   ([`Vector::point`]) and directions ([`Vector::direction`]) can be told
//!   apart and [`Matrix::homogeneous`] can translate.
//!
//! The arithmetic operators (`+ - * /`, with a scalar on either side) act
//! **element-wise** on both vectors and matrices. The linear-algebra products
//! (matrix product, inner product) are spelled [`Dot::dot`]; the cross product
//! is [`Vector::cross`].
//!
//! ```
//! use isomancy_math::{Dot, HexSpace2D, Vector};
//!
//! // The two hex axes are unit length and 120° apart.
//! let q = Vector::<HexSpace2D, 2>::new(1.0, 0.0);
//! let r = Vector::<HexSpace2D, 2>::new(0.0, 1.0);
//! assert!((q.dot(&r) - (-0.5)).abs() < 1e-6);
//! // q + r is the third hex direction, also one unit long.
//! assert!(((q + r).length() - 1.0).abs() < 1e-6);
//! ```
//!
//! # Mixing spaces does not compile
//!
//! Vector arithmetic needs both vectors to be in the same space:
//!
//! ```compile_fail,E0277
//! use isomancy_math::{HexSpace2D, OrthSpace, Vector};
//!
//! let hex = Vector::<HexSpace2D, 2>::new(1.0, 0.0);
//! let orth = Vector::<OrthSpace<2>, 2>::new(1.0, 0.0);
//! let _ = hex + orth;
//! ```
//!
//! A transform only accepts vectors of the space it starts from:
//!
//! ```compile_fail,E0277
//! use isomancy_math::{Dot, HexSpace2D, Matrix, OrthSpace, Transform, Vector};
//!
//! let to_orth = Transform::<HexSpace2D, OrthSpace<2>, 2, 2>::new(Matrix::IDENTITY);
//! let orth = Vector::<OrthSpace<2>, 2>::new(1.0, 0.0);
//! let _: Vector<OrthSpace<2>, 2> = to_orth.dot(&orth);
//! ```
//!
//! Composed transforms must meet in the same space:
//!
//! ```compile_fail,E0277
//! use isomancy_math::{Dot, HexSpace2D, Matrix, OrthSpace, Transform};
//!
//! let to_orth = Transform::<HexSpace2D, OrthSpace<2>, 2, 2>::new(Matrix::IDENTITY);
//! let _: Transform<HexSpace2D, OrthSpace<2>, 2, 2> = to_orth.dot(&to_orth);
//! ```

#![warn(missing_docs)]

pub mod consts;

mod cross;
mod dot;
mod matrix;
mod operations;
mod rotation;
mod space;
mod transform;
mod vector;

mod add;
mod div;
mod inv;
mod mul;
mod neg;
mod sub;

#[cfg(test)]
mod test_utils;
#[cfg(test)]
mod tests;

use operations as op;

pub use dot::Dot;
pub use matrix::Matrix;
pub use op::const_sqrt;
pub use rotation::{Rotation2D, Rotation3D};
pub use space::{HexSpace2D, HexSpace3D, HexSpaceFull, Homogeneous, OrthSpace, Space};
pub use transform::Transform;
pub use vector::Vector;

pub use num_traits::{ConstOne, ConstZero, Inv, One, Zero};
