use ion_dev_config_meter::{classify, score, Signal};
#[test]
fn fixture_decisions() {
    let signal = Signal { demand: 91, capacity: 70, latency: 15, risk: 11, weight: 6 };
    assert_eq!(score(signal), 174);
    assert_eq!(classify(signal), "accept");
    let signal = Signal { demand: 91, capacity: 94, latency: 27, risk: 21, weight: 12 };
    assert_eq!(score(signal), 132);
    assert_eq!(classify(signal), "review");
    let signal = Signal { demand: 99, capacity: 95, latency: 27, risk: 19, weight: 8 };
    assert_eq!(score(signal), 149);
    assert_eq!(classify(signal), "review");
}
