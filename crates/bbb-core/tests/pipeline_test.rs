//! Integration tests for the translation pipeline

use bbb_core::{BufferMode, Language, OutputMode, SubscriptionTier, Feature};

#[test]
fn test_buffer_modes() {
    assert_eq!(BufferMode::Realtime.duration_ms(), 100);
    assert_eq!(BufferMode::Balanced.duration_ms(), 1500);
    assert_eq!(BufferMode::Accurate.duration_ms(), 4000);
}

#[test]
fn test_subscription_tier_features() {
    let free = SubscriptionTier::Free;
    let pro = SubscriptionTier::Pro;
    let enterprise = SubscriptionTier::Enterprise;

    // Free tier
    assert!(free.has_feature(Feature::LocalModels));
    assert!(!free.has_feature(Feature::CloudApis));
    assert!(!free.has_feature(Feature::PrioritySupport));

    // Pro tier
    assert!(pro.has_feature(Feature::LocalModels));
    assert!(pro.has_feature(Feature::CloudApis));
    assert!(!pro.has_feature(Feature::CustomModels));

    // Enterprise tier
    assert!(enterprise.has_feature(Feature::LocalModels));
    assert!(enterprise.has_feature(Feature::CloudApis));
    assert!(enterprise.has_feature(Feature::PrioritySupport));
    assert!(enterprise.has_feature(Feature::CustomModels));
    assert!(enterprise.has_feature(Feature::TeamCollaboration));
}

#[test]
fn test_language_codes() {
    assert_eq!(Language::En.as_code(), "en");
    assert_eq!(Language::Fr.as_code(), "fr");
    assert_eq!(Language::Auto.as_code(), "auto");
    assert_eq!(Language::Other("custom".to_string()).as_code(), "custom");
}
