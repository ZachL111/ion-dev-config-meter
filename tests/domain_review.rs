use ion_dev_config_meter::domain_review::{review_lane, review_score, DomainCase};

#[test]
fn domain_review_case_is_stable() {
    let case = DomainCase { signal: 56, slack: 29, drag: 20, confidence: 48 };
    assert_eq!(review_score(case), 129);
    assert_eq!(review_lane(case), "watch");
}
