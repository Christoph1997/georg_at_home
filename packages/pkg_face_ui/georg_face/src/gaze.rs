//! Converts the face position from the camera (mm) into a gaze direction for the eyes.
//!
//! Input (`/face_center`, `std_msgs/Float32MultiArray`): `[x, y, z]` in mm in the camera frame.
//! - `x`: sideways from the camera's view
//! - `y`: up (+) / down (-)
//! - `z`: distance from the camera (forward)
//!
//! Output: normalized gaze for `face::set_gaze`, `-1..1` per axis
//! (`-1` = left/bottom edge of the eye, `+1` = right/top edge).
//!
//! The camera sits in the head, so the position is always relative to where the head
//! currently points. When the head turns towards the person, `x`/`y` shrink towards 0
//! and the eyes drift back to the centre on their own: eyes lead, head follows.

/// `true`: use the measured distance `z` (variant A).
/// `false`: ignore `z` and assume a fixed distance (variant B).
pub const USE_DISTANCE: bool = true;

/// Eye angle at which the pupils reach the edge of the eye (`GAZE_MAX` in face.rs).
/// Larger value = calmer eyes, smaller value = eyes hit the edge sooner.
const MAX_GAZE_ANGLE: f32 = 30.0 * std::f32::consts::PI / 180.0;

/// Distance assumed when no (valid) `z` is available, in mm.
const ASSUMED_DISTANCE_MM: f32 = 1000.0;

/// Camera position relative to the middle between the two eyes on the display, in mm.
/// The camera is ~100 mm below the display centre.
const CAMERA_OFFSET_X_MM: f32 = 0.0;
const CAMERA_OFFSET_Y_MM: f32 = -100.0;

/// The camera looks forward, the display faces the person: the robot's right is the
/// viewer's left, so `x` is flipped. `y` keeps its sign.
const FLIP_X: f32 = -1.0;
const FLIP_Y: f32 = 1.0;

/// Converts a `/face_center` message into a gaze direction, using the variant selected by
/// [`USE_DISTANCE`]. Returns `None` for too few values or "no face" (`[0, 0, 0]`).
pub fn from_face_center(data: &[f32]) -> Option<(f32, f32)> {
    if is_no_face(data) {
        return None; // keep the last target, no jump to the centre
    }
    if USE_DISTANCE {
        with_distance(data)
    } else {
        without_distance(data)
    }
}

/// The publisher sends `[0, 0, 0]` when the face is lost for a moment.
fn is_no_face(data: &[f32]) -> bool {
    data.iter().all(|v| *v == 0.0)
}

/// Variant A: real angle to the face from the measured distance `z`.
///
/// Exact at any distance: a face 200 mm to the side at 0.5 m (~22°) gets a stronger
/// eye movement than one 200 mm to the side at 3 m (~4°).
/// The 100 mm camera offset also gets its correct angle (bigger effect up close).
/// Falls back to [`ASSUMED_DISTANCE_MM`] if `z` is missing or not positive.
pub fn with_distance(data: &[f32]) -> Option<(f32, f32)> {
    let [x, y, ..] = *data else { return None };
    let z = data
        .get(2)
        .copied()
        .filter(|z| *z > 0.0)
        .unwrap_or(ASSUMED_DISTANCE_MM);
    Some(to_gaze(x, y, z))
}

/// Variant B: ignores `z` and always assumes [`ASSUMED_DISTANCE_MM`].
///
/// Only correct when the person stands at about that distance. Closer people get too small
/// an eye movement, people further away too large a one (the eyes then look past them).
pub fn without_distance(data: &[f32]) -> Option<(f32, f32)> {
    let [x, y, ..] = *data else { return None };
    Some(to_gaze(x, y, ASSUMED_DISTANCE_MM))
}

/// Position in the camera frame (mm) -> angle seen from the eyes -> normalized gaze.
fn to_gaze(x: f32, y: f32, z: f32) -> (f32, f32) {
    // shift from the camera to the eyes: the camera sits below the eyes, so the
    // face appears lower by the offset when seen from the eyes
    let x = x + CAMERA_OFFSET_X_MM;
    let y = y + CAMERA_OFFSET_Y_MM;

    let yaw = x.atan2(z);
    let pitch = y.atan2(z);

    (
        FLIP_X * yaw / MAX_GAZE_ANGLE,
        FLIP_Y * pitch / MAX_GAZE_ANGLE,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-3
    }

    #[test]
    fn too_few_values_are_ignored() {
        assert_eq!(with_distance(&[]), None);
        assert_eq!(with_distance(&[100.0]), None);
        assert_eq!(without_distance(&[100.0]), None);
    }

    #[test]
    fn face_in_front_of_eyes_looks_straight() {
        // face exactly at eye height, i.e. the camera offset above the camera
        let (gx, gy) = with_distance(&[0.0, -CAMERA_OFFSET_Y_MM, 800.0]).unwrap();
        assert!(close(gx, 0.0) && close(gy, 0.0));
    }

    #[test]
    fn lost_face_is_ignored() {
        assert_eq!(from_face_center(&[0.0, 0.0, 0.0]), None);
        // a real face straight in front of the camera is still a target
        assert!(from_face_center(&[0.0, 0.0, 1000.0]).is_some());
    }

    #[test]
    fn x_is_flipped_y_is_not() {
        let (gx, gy) = with_distance(&[200.0, 210.0, 1000.0]).unwrap();
        assert!(gx < 0.0, "x should be flipped");
        assert!(gy > 0.0, "y should not be flipped");
    }

    #[test]
    fn face_at_30_degrees_reaches_the_edge() {
        let z = 1000.0;
        let x = z * MAX_GAZE_ANGLE.tan();
        let (gx, _) = with_distance(&[x, 10.0, z]).unwrap();
        assert!(close(gx, -1.0));
    }

    #[test]
    fn distance_changes_the_angle() {
        // same sideways offset, closer person -> stronger eye movement
        let (near, _) = with_distance(&[200.0, 10.0, 500.0]).unwrap();
        let (far, _) = with_distance(&[200.0, 10.0, 3000.0]).unwrap();
        assert!(near.abs() > far.abs());

        // without distance both give the same value
        let (near_b, _) = without_distance(&[200.0, 10.0, 500.0]).unwrap();
        let (far_b, _) = without_distance(&[200.0, 10.0, 3000.0]).unwrap();
        assert!(close(near_b, far_b));
    }

    #[test]
    fn missing_or_invalid_z_falls_back() {
        let a = with_distance(&[200.0, 10.0]).unwrap();
        let b = with_distance(&[200.0, 10.0, 0.0]).unwrap();
        let c = without_distance(&[200.0, 10.0, 0.0]).unwrap();
        assert_eq!(a, c);
        assert_eq!(b, c);
    }
}
