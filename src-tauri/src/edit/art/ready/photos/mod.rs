// Photographs and single things that come with TCursor, so that a ready-made graphic shows something real before
// the user has put in their own. A picture model made them, and each file says so.
pub struct Photo {
    pub id: &'static str,
    pub name: &'static str,
    pub say: &'static str,
    pub jpeg: &'static [u8],
    // A thing without its ground. Its file has the colour on the left and the outline on the right.
    pub cut: bool,
}

macro_rules! photo {
    ($key:literal, $name:literal, $say:literal) => {
        photo!($key, $name, $say, false)
    };
    ($key:literal, $name:literal, $say:literal, $cut:literal) => {
        Photo {
            id: concat!("@photo-", $key),
            name: $name,
            say: $say,
            jpeg: include_bytes!(concat!($key, ".jpg")),
            cut: $cut,
        }
    };
}

pub static PHOTOS: [Photo; 35] = [
    photo!(
        "harbour",
        "Harbour",
        "Two boats on still water in fog, first light, wide and calm, much sky."
    ),
    photo!(
        "room",
        "Guest room",
        "A bed by a window above the sea, low morning sun on the wall."
    ),
    photo!(
        "lighthouse",
        "Lighthouse",
        "A lighthouse on a dark cliff at blue hour, its beam in the haze, much sky."
    ),
    photo!(
        "cup",
        "Hands and a cup",
        "Two hands around a dark cup at a window, steam, deep shadow."
    ),
    photo!(
        "train",
        "Coast train",
        "A red train along a rocky coast, seen from above."
    ),
    photo!(
        "swimmer",
        "Swimmer",
        "A swimmer with an orange cap in dark green water, from straight above, very empty."
    ),
    photo!("oranges", "Oranges", "Crates of oranges in hard low sun."),
    photo!(
        "street",
        "Night street",
        "A wet old street at night, one warm window."
    ),
    photo!(
        "bowls",
        "Pottery",
        "Shelves with stone coloured bowls in side light."
    ),
    photo!(
        "ridge",
        "Ridges",
        "Mountain ridges at first light, mist between them."
    ),
    photo!(
        "dune",
        "Dune",
        "The edge of a dune, one side apricot, one side blue, somebody tiny on it."
    ),
    photo!(
        "coat",
        "Yellow coat",
        "Somebody in a yellow coat on a pier, from behind, in the rain. Tall."
    ),
    photo!(
        "mara",
        "Mara",
        "A portrait: a woman with short grey hair, window light."
    ),
    photo!(
        "jonas",
        "Jonas",
        "A portrait: a man with a beard and a navy jumper."
    ),
    photo!(
        "amina",
        "Amina",
        "A portrait: a young woman with braids, evening sun."
    ),
    photo!("bay-dawn", "Bay at dawn", "A bay with a village on its hill before sunrise, mist. The same frame as the other three bays."),
    photo!("bay-noon", "Bay at noon", "The same bay in full daylight."),
    photo!("bay-dusk", "Bay at dusk", "The same bay, all in orange."),
    photo!("bay-night", "Bay at night", "The same bay under stars, its lights in the water."),
    photo!("old-quay", "Quay, then", "A harbour long ago, black and white, scratched. The same frame as `new-quay`."),
    photo!("new-quay", "Quay, now", "The same harbour today, blue sky, glass house, sailing boats."),
    photo!("steppe", "Evening hills", "Dry grass and hills in low golden sun, much pale sky."),
    photo!("crowd", "Concert", "Raised hands before a stage in warm haze, dark in front."),
    photo!("orange", "Orange", "Half an orange from above, round.", true),
    photo!("record", "Record", "A black vinyl record with an orange label, round.", true),
    photo!("clock", "Clock", "A white wall clock without numbers, round.", true),
    photo!("coffee", "Coffee", "A white cup of black coffee from above, round.", true),
    photo!("lens", "Lens", "A camera lens from the front, round.", true),
    photo!("moon", "Moon", "The full moon, round.", true),
    photo!("car", "Red car", "A small red car of the seventies from the side, driving to the left.", true),
    photo!("plane", "Paper plane", "A folded white paper plane, flying to the left.", true),
    photo!("key", "Brass key", "An old brass key, lying.", true),
    photo!("toy", "Felt owl", "A friendly green owl of felt, from the front.", true),
    photo!("trophy", "Gold cup", "A gold cup on a black foot.", true),
    photo!("stone", "Stones", "Four grey river stones on top of each other.", true),
];

pub fn photo(id: &str) -> Option<&'static Photo> {
    PHOTOS.iter().find(|p| p.id == id)
}
