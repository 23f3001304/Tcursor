use super::in_words;

#[test]
fn numbers_become_words() {
    let all = [
        ("It has 7 parts.", "It has seven parts."),
        (
            "That is 38,000 of them,",
            "That is thirty-eight thousand of them,",
        ),
        ("1,250,001", "one million two hundred fifty thousand one"),
        ("3.05 seconds", "three point zero five seconds"),
        ("About 40% of it.", "About forty percent of it."),
        (
            "It costs $12, not \u{20ac}1.",
            "It costs twelve dollars, not one euro.",
        ),
        ("Agent 007 & I", "Agent zero zero seven and I"),
        ("a 16:9 film", "a sixteen nine film"),
        (
            "the 2nd, the 20th and the 101st",
            "the second, the twentieth and the one hundred first",
        ),
    ];
    for (from, to) in all {
        assert_eq!(in_words(from), to);
    }
}

#[test]
fn a_year_is_said_as_one() {
    let all = [
        ("In 2026,", "In twenty twenty-six,"),
        ("1984", "nineteen eighty-four"),
        ("1905", "nineteen oh five"),
        ("1900", "nineteen hundred"),
        ("2005", "two thousand five"),
        ("the 1990s", "the nineteen nineties"),
        ("1,984", "one thousand nine hundred eighty-four"),
    ];
    for (from, to) in all {
        assert_eq!(in_words(from), to);
    }
}

#[test]
fn a_name_with_a_number_in_it_is_said_piece_by_piece() {
    let all = [
        ("B2B", "B two B"),
        ("in 4K.", "in four K."),
        ("(3D)", "(three D)"),
        ("v1.2.3", "v one point two point three"),
        ("no numbers", "no numbers"),
    ];
    for (from, to) in all {
        assert_eq!(in_words(from), to);
    }
}
