use flux_energy::{ApoptosisLevel, AtpPool, CircadianRhythm, EnergyResult};

#[test]
fn rhythm_cosine_landmarks() {
    let r = CircadianRhythm::default();
    assert!((r.multiplier(14) - 1.0).abs() < 1e-6);
    assert!((r.multiplier(2) - 0.2).abs() < 1e-6);
    assert!((r.multiplier(8) - 0.6).abs() < 1e-6);
    assert!((r.multiplier(20) - 0.6).abs() < 1e-6);
}

#[test]
fn consume_is_all_or_nothing_and_refuses_bad_costs() {
    let mut pool = AtpPool::new(10.0, 1.0, 2.0);
    assert!(matches!(
        pool.consume(-5.0),
        EnergyResult::Insufficient { .. }
    ));
    assert!(matches!(
        pool.consume(f64::NAN as f32),
        EnergyResult::Insufficient { .. }
    ));
    assert_eq!(pool.fraction(), 1.0);
    assert!(matches!(
        pool.consume(11.0),
        EnergyResult::Insufficient { .. }
    ));
    assert_eq!(pool.fraction(), 1.0);
}

#[test]
fn crisis_thresholds() {
    let mut pool = AtpPool::new(100.0, 1.0, 2.0);
    pool.consume(60.0);
    assert_eq!(pool.apoptosis_level(), ApoptosisLevel::LowEnergy);
    pool.consume(20.0);
    assert_eq!(pool.apoptosis_level(), ApoptosisLevel::Starving);
    pool.consume(15.0);
    assert_eq!(pool.apoptosis_level(), ApoptosisLevel::Critical);
}
