//! `Vector::cross` in orthonormal and hex space.

use crate::{
    consts::{FRAC_1_SQRT_3, FRAC_2_SQRT_3, FRAC_PI_2, SQRT_3},
    ConstZero, Dot, Matrix, OrthSpace, Rotation3D, Space, Transform, Vector,
};

use crate::test_utils::{assert_close, H3, O3};

/// Orthonormal, but left-handed: z is mirrored.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Mirrored;
impl Space<3> for Mirrored {
    const BASIS: Matrix<3, 3> = Matrix::new([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, -1.0]]);
}

/// The hex basis with its height axis mirrored: skewed and left-handed.
#[derive(Debug, Clone, Copy, PartialEq)]
struct MirroredHex;
impl Space<3> for MirroredHex {
    const BASIS: Matrix<3, 3> =
        Matrix::new([[1.0, 0.0, 0.0], [-0.5, SQRT_3 / 2.0, 0.0], [0.0, 0.0, -1.0]]);
}

/// Assert that the cross product in the left-handed `S` is the negative of
/// the right-handed one in the reference frame.
fn assert_cross_is_flipped<S: Space<3>>(to_orth: Transform<S, OrthSpace<3>, 3, 3>) {
    let u = Vector::<S, 3>::new(1.0, 2.0, 3.0);
    let v = Vector::<S, 3>::new(3.0, 2.0, 1.0);
    let right_handed = to_orth.dot(&u).cross(&to_orth.dot(&v));

    assert_close(to_orth.dot(&u.cross(&v)), -right_handed);
}

const X: O3 = O3::new(1.0, 0.0, 0.0);
const Y: O3 = O3::new(0.0, 1.0, 0.0);
const Z: O3 = O3::new(0.0, 0.0, 1.0);

const E_Q: H3 = H3::new(1.0, 0.0, 0.0);
const E_R: H3 = H3::new(0.0, 1.0, 0.0);
const E_H: H3 = H3::new(0.0, 0.0, 1.0);

#[test]
fn orthonormal_basis_is_right_handed() {
    assert_eq!(Z, X.cross(&Y));
    assert_eq!(X, Y.cross(&Z));
    assert_eq!(Y, Z.cross(&X));
    assert_eq!(-Y, X.cross(&Z));
}

#[test]
fn orthonormal_cross() {
    let u = O3::new(1.0, 2.0, 3.0);
    let v = O3::new(4.0, 5.0, 6.0);

    assert_eq!(O3::new(-3.0, 6.0, -3.0), u.cross(&v));
    assert_eq!(-u.cross(&v), v.cross(&u));
}

#[test]
fn cross_of_parallel_vectors_is_zero() {
    let u = O3::new(1.0, 2.0, 3.0);
    assert_eq!(O3::ZERO, u.cross(&u));
    assert_eq!(O3::ZERO, u.cross(&(-2.0 * u)));
    assert_close(E_Q.cross(&(3.0 * E_Q)), [0.0; 3]);
}

#[test]
fn hex_ground_axes_cross_to_up() {
    // q × r points along +h with the area of the unit cell, √3/2.
    assert_close(E_Q.cross(&E_R), [0.0, 0.0, SQRT_3 / 2.0]);
    assert_close(E_R.cross(&E_Q), [0.0, 0.0, -SQRT_3 / 2.0]);
}

#[test]
fn hex_cross_with_height_stays_on_the_ground() {
    // In reference coordinates q × h = -y, which is -(q/√3 + 2r/√3).
    assert_close(E_Q.cross(&E_H), [-FRAC_1_SQRT_3, -FRAC_2_SQRT_3, 0.0]);
    assert_close(E_H.cross(&E_Q), [FRAC_1_SQRT_3, FRAC_2_SQRT_3, 0.0]);
}

#[test]
fn hex_cross() {
    let u = H3::new(1.0, 2.0, 3.0);
    let v = H3::new(3.0, 2.0, 1.0);

    assert_close(u.cross(&v), [0.0, 4.0 * SQRT_3, -2.0 * SQRT_3]);
    assert_close(v.cross(&u), -u.cross(&v));
}

#[test]
fn cross_follows_the_handedness_of_the_space() {
    const { assert!(Mirrored::IS_ORTHONORMAL) };
    const { assert!(!MirroredHex::IS_ORTHONORMAL) };

    assert_cross_is_flipped::<Mirrored>(Transform::new(Matrix::IDENTITY));
    assert_cross_is_flipped::<MirroredHex>(Transform::new(Matrix::IDENTITY));
}

#[test]
fn rotation_follows_the_reference_frame_unlike_cross() {
    type V = Vector<Mirrored, 3>;
    // Mirrored z points down, so a right-handed quarter turn takes y to x.
    let turn = Rotation3D::<Mirrored>::from_radians(V::Z, FRAC_PI_2).to_transform();

    assert_close(turn.dot(&V::Y), V::X);
    assert_eq!(V::Z, V::X.cross(&V::Y));
}
