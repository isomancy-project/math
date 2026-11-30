//! Mathematical constants as `f32`.
//!
//! Re-exports everything `core::f32::consts` already offers on stable Rust,
//! and adds the roots the hex and isometric math needs (`√3`, `√(2/3)`, ...)
//! plus a few that `std` only provides behind unstable features.

pub use core::f32::consts::{
    E, EULER_GAMMA, FRAC_1_PI, FRAC_1_SQRT_2, FRAC_2_PI, FRAC_2_SQRT_PI, FRAC_PI_2, FRAC_PI_3,
    FRAC_PI_4, FRAC_PI_6, FRAC_PI_8, GOLDEN_RATIO, LN_10, LN_2, LOG10_2, LOG10_E, LOG2_10, LOG2_E,
    PI, SQRT_2, TAU,
};

/// 1/√π
pub const FRAC_1_SQRT_PI: f32 = 0.564189583547756286948079451560772586_f32;
/// 1/√(2π)
#[doc(alias = "FRAC_1_SQRT_TAU")]
pub const FRAC_1_SQRT_2PI: f32 = 0.398942280401432677939946059934381868_f32;

/// √3 - twice the height of a unit hex triangle.
pub const SQRT_3: f32 = 1.732050807568877293527446341505872367_f32;
/// √(2/3) = cos(35.264°) - the on-screen rise per unit height in a true
/// isometric view.
pub const SQRT_FRAC_2_3: f32 = 0.8164965809277260327324280249019638_f32;
/// 1/√3 = sin(35.264°) - the ground foreshortening of a true isometric
/// view.
pub const FRAC_1_SQRT_3: f32 = 0.577350269189625764509148780501957456_f32;
/// 2/√3
pub const FRAC_2_SQRT_3: f32 = 1.154700538379251529018297561003915_f32;

/// √5
pub const SQRT_5: f32 = 2.23606797749978969640917366873127623_f32;
/// √(2/5)
pub const SQRT_FRAC_2_5: f32 = 0.632455532033675866399778708886543707_f32;
/// √(3/5)
pub const SQRT_FRAC_3_5: f32 = 0.7745966692414833770358530799564799_f32;
/// 1/√5
pub const FRAC_1_SQRT_5: f32 = 0.44721359549995793928183473374625524_f32;
/// 2/√5
pub const FRAC_2_SQRT_5: f32 = 0.894427190999915878563669467492510431_f32;

#[cfg(test)]
mod tests;
