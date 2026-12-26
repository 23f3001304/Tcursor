pub const WINDOW_STEP: u32 = 2_048;
pub const MIN_WINDOW: u32 = 8_192;
pub const MAX_WINDOW: u32 = 32_768;
pub const ANSWER_TOKENS: u32 = 4_096;
pub const IMAGE_TOKENS: u32 = 640;

pub fn tokens(text: &str) -> u32 {
    let thirds: u32 = text
        .chars()
        .map(|c| match c {
            'a'..='z' | 'A'..='Z' | ' ' => 1,
            _ => 3,
        })
        .sum();
    thirds.div_ceil(3)
}

fn besides(system: &str, images: usize) -> u32 {
    tokens(system) + images as u32 * IMAGE_TOKENS + ANSWER_TOKENS
}

pub fn window(system: &str, user: &str, images: usize) -> u32 {
    (besides(system, images) + tokens(user))
        .next_multiple_of(WINDOW_STEP)
        .clamp(MIN_WINDOW, MAX_WINDOW)
}

pub fn room(system: &str, images: usize) -> u32 {
    MAX_WINDOW.saturating_sub(besides(system, images))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_window_grows_in_steps_and_stays_inside_its_limits() {
        assert_eq!(window("", "", 0), MIN_WINDOW);
        let long = "7".repeat(9_000);
        let w = window("", &long, 0);
        assert_eq!(w % WINDOW_STEP, 0);
        assert!(w >= 9_000 + ANSWER_TOKENS && w < 9_000 + ANSWER_TOKENS + WINDOW_STEP);
        assert_eq!(window("", &"7".repeat(90_000), 0), MAX_WINDOW);
    }

    #[test]
    fn pictures_and_the_answer_have_their_own_room() {
        let text = "7".repeat(6_000);
        assert_eq!(
            window("", &text, 16) - window("", &text, 0),
            (16 * IMAGE_TOKENS).next_multiple_of(WINDOW_STEP)
        );
        assert_eq!(room("", 0), MAX_WINDOW - ANSWER_TOKENS);
        assert_eq!(room("", 16), room("", 0) - 16 * IMAGE_TOKENS);
    }

    #[test]
    fn what_fills_the_room_exactly_still_fits_the_window() {
        let system = "You edit recordings.";
        let user = "7".repeat(room(system, 4) as usize);
        assert!(besides(system, 4) + tokens(&user) <= window(system, &user, 4));
    }

    #[test]
    fn numbers_cost_a_token_a_digit_and_words_far_less() {
        assert_eq!(tokens("12.5"), 4);
        assert_eq!(tokens("typing"), 2);
        assert_eq!(tokens("नमस्ते"), 6);
    }
}
