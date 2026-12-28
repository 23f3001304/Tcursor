use super::whole;
use crate::asr::models::ModelSpec;
use crate::process::sha256::sha256_hex;

#[test]
fn a_model_that_was_damaged_is_thrown_away_and_a_good_one_stays() {
    let p = std::env::temp_dir().join(format!("tcursor-asr-whole-{}.bin", std::process::id()));
    std::fs::write(&p, b"abc").unwrap();
    let good = sha256_hex(b"abc");
    let spec = |sha256: &'static str| ModelSpec {
        sha256,
        ..crate::asr::models::VAD_MODEL
    };
    assert!(whole(&p, &spec(good.leak())));
    assert!(p.exists());
    assert!(!whole(&p, &spec("0")));
    assert!(!p.exists(), "a damaged model must not be left on disk");
}
