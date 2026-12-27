use super::*;

fn value(text: &str) -> f64 {
    Figure::read(text).unwrap().value
}

#[test]
fn it_reads_numbers_the_way_people_write_them() {
    assert_eq!(value("38"), 38.0);
    assert_eq!(value("38.5"), 38.5);
    assert_eq!(value("38,5"), 38.5);
    assert_eq!(value("1,250,000"), 1_250_000.0);
    assert_eq!(value("1.250.000,75"), 1_250_000.75);
    assert_eq!(value("12,000"), 12_000.0);
    assert_eq!(value("1 250"), 1250.0);
    assert_eq!(value("$4.2"), 4.2);
    assert!(Figure::read("many").is_none());
    assert!(Figure::read("").is_none());
}

#[test]
fn what_stands_around_the_number_stays() {
    let f = Figure::read("about $4.2 a day").unwrap();
    assert_eq!((f.before, f.after), ("about $", " a day"));
}

#[test]
fn it_counts_up_in_the_same_writing_and_ends_as_typed() {
    let f = Figure::read("1,250,000").unwrap();
    assert_eq!(f.at(0.0), "0");
    assert_eq!(f.at(0.5), "625,000");
    assert_eq!(f.at(1.0), "1,250,000");
    let f = Figure::read("38,5").unwrap();
    assert_eq!(f.at(0.5), "19,2");
    assert_eq!(f.at(1.0), "38,5");
    assert_eq!(Figure::read("007").unwrap().at(1.0), "007");
}
