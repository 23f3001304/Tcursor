// The land of the Earth as one bit for every field of one degree, from the north down and from the west to the east,
// drawn for maps made of dots: 360 across, 180 down.
const LAND: &[u8; 8100] = include_bytes!("land.bin");

// Whether there is land at a place, in degrees to the east and to the north.
pub fn land(east: f32, north: f32) -> bool {
    if !(-90.0..=90.0).contains(&north) || !east.is_finite() {
        return false;
    }
    let across = ((east + 180.0).rem_euclid(360.0) as usize).min(359);
    let down = ((90.0 - north) as usize).min(179);
    let at = down * 360 + across;
    LAND[at / 8] >> (7 - at % 8) & 1 == 1
}
