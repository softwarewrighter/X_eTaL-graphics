//! wgpu's adapter data to ours, and probing real adapters.

use graphics_core::{Backend, Error, Feature, KeyLimits, Platform};
use graphics_wgpu::{features_of, key_limits_of, probe, probe_backends};

#[test]
fn wgpu_default_limits_are_the_g1_minimum() {
    assert_eq!(key_limits_of(&wgpu::Limits::defaults()), KeyLimits::G1_MIN);
}

#[test]
fn wgpu_features_map_to_ours_in_report_order() {
    let f = wgpu::Features::TIMESTAMP_QUERY
        | wgpu::Features::INDIRECT_FIRST_INSTANCE
        | wgpu::Features::EXPERIMENTAL_RAY_QUERY;
    assert_eq!(
        features_of(f),
        [
            Feature::IndirectFirstInstance,
            Feature::TimestampQuery,
            Feature::RayQuery
        ]
    );
}

#[test]
fn no_wgpu_features_is_no_features() {
    assert!(features_of(wgpu::Features::empty()).is_empty());
}

#[test]
fn every_feature_has_a_wgpu_flag() {
    assert_eq!(features_of(wgpu::Features::all()), Feature::ALL);
}

#[test]
fn probing_no_backends_finds_no_adapters() {
    assert!(probe_backends(wgpu::Backends::empty()).is_empty());
}

#[test]
fn an_unavailable_backend_is_refused_before_probing() {
    let platform = Platform::current();
    let missing = Backend::ALL[1..]
        .iter()
        .copied()
        .find(|&b| !platform.offers(b))
        .unwrap();
    assert!(matches!(probe(missing), Err(Error::Unavailable { .. })));
}

#[test]
fn probing_this_hosts_primary_backend_reports_its_adapters() {
    match probe(Backend::Auto) {
        Err(Error::NoAdapter(b)) => eprintln!("SKIP: no {b} adapter on this host"),
        Err(e) => panic!("unexpected error: {e}"),
        Ok(report) => {
            assert_eq!(report.requested, "auto");
            assert_eq!(report.backend, Platform::current().primary().name());
            assert!(!report.adapters.is_empty());
            for a in &report.adapters {
                assert!(!a.name.is_empty());
                assert_eq!(a.backend, report.backend);
            }
        }
    }
}
