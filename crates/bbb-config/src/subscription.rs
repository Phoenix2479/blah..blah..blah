//! Subscription management

use bbb_types::{Feature, SubscriptionTier};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Subscription information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Subscription {
    /// Current subscription tier
    pub tier: SubscriptionTier,
    /// Subscription start date
    pub started_at: Option<DateTime<Utc>>,
    /// Subscription end date (if applicable)
    pub expires_at: Option<DateTime<Utc>>,
    /// Whether trial is active
    pub trial_active: bool,
    /// Trial end date
    pub trial_ends_at: Option<DateTime<Utc>>,
    /// Stripe/ payment provider customer ID
    pub customer_id: Option<String>,
    /// Subscription ID from payment provider
    pub subscription_id: Option<String>,
}

impl Default for Subscription {
    fn default() -> Self {
        Self {
            tier: SubscriptionTier::Free,
            started_at: None,
            expires_at: None,
            trial_active: false,
            trial_ends_at: None,
            customer_id: None,
            subscription_id: None,
        }
    }
}

impl Subscription {
    /// Create a new free subscription
    pub fn free() -> Self {
        Self::default()
    }

    /// Create a pro subscription
    pub fn pro(subscription_id: String, customer_id: String) -> Self {
        Self {
            tier: SubscriptionTier::Pro,
            started_at: Some(Utc::now()),
            expires_at: None, // Renewing subscription
            trial_active: false,
            trial_ends_at: None,
            customer_id: Some(customer_id),
            subscription_id: Some(subscription_id),
        }
    }

    /// Create a trial subscription
    pub fn trial(days: i64) -> Self {
        Self {
            tier: SubscriptionTier::Free, // Start as free, upgrade after trial
            started_at: Some(Utc::now()),
            expires_at: None,
            trial_active: true,
            trial_ends_at: Some(Utc::now() + chrono::Duration::days(days)),
            customer_id: None,
            subscription_id: None,
        }
    }

    /// Check if subscription is active
    pub fn is_active(&self) -> bool {
        match self.expires_at {
            Some(expires) => Utc::now() < expires,
            None => true,
        }
    }

    /// Check if trial is still valid
    pub fn is_trial_valid(&self) -> bool {
        if !self.trial_active {
            return false;
        }
        match self.trial_ends_at {
            Some(ends) => Utc::now() < ends,
            None => false,
        }
    }

    /// Check if feature is available
    pub fn has_feature(&self, feature: Feature) -> bool {
        // Trial users get Pro features
        let effective_tier = if self.is_trial_valid() {
            SubscriptionTier::Pro
        } else {
            self.tier
        };

        effective_tier.has_feature(feature)
    }

    /// Days remaining in trial
    pub fn trial_days_remaining(&self) -> Option<i64> {
        self.trial_ends_at.map(|ends| {
            let now = Utc::now();
            if now >= ends {
                0
            } else {
                (ends - now).num_days()
            }
        })
    }

    /// Get display name for current tier
    pub fn tier_display_name(&self) -> String {
        if self.is_trial_valid() {
            "Pro (Trial)".to_string()
        } else {
            match self.tier {
                SubscriptionTier::Free => "Free".to_string(),
                SubscriptionTier::Pro => "Pro".to_string(),
                SubscriptionTier::Enterprise => "Enterprise".to_string(),
            }
        }
    }
}

/// Subscription plans for display
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubscriptionPlan {
    /// Plan ID
    pub id: String,
    /// Plan name
    pub name: String,
    /// Monthly price in cents
    pub price_monthly: u32,
    /// Yearly price in cents
    pub price_yearly: u32,
    /// Features included
    pub features: Vec<PlanFeature>,
    /// Recommended plan
    pub recommended: bool,
}

/// Plan feature description
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlanFeature {
    /// Feature name
    pub name: String,
    /// Feature description
    pub description: String,
    /// Whether included
    pub included: bool,
}

/// Get available subscription plans
pub fn get_subscription_plans() -> Vec<SubscriptionPlan> {
    vec![
        SubscriptionPlan {
            id: "free".to_string(),
            name: "Free".to_string(),
            price_monthly: 0,
            price_yearly: 0,
            features: vec![
                PlanFeature {
                    name: "Local AI Models".to_string(),
                    description: "Use Whisper, NLLB, and Piper on your device".to_string(),
                    included: true,
                },
                PlanFeature {
                    name: "Unlimited Local Transcription".to_string(),
                    description: "No limits on local model usage".to_string(),
                    included: true,
                },
                PlanFeature {
                    name: "Cloud API Integration".to_string(),
                    description: "Use OpenAI, DeepL, ElevenLabs".to_string(),
                    included: false,
                },
            ],
            recommended: false,
        },
        SubscriptionPlan {
            id: "pro".to_string(),
            name: "Pro".to_string(),
            price_monthly: 999,  // $9.99
            price_yearly: 9990,  // $99.90 (2 months free)
            features: vec![
                PlanFeature {
                    name: "Everything in Free".to_string(),
                    description: "All free features included".to_string(),
                    included: true,
                },
                PlanFeature {
                    name: "Cloud API Integration".to_string(),
                    description: "Connect your own API keys for better quality".to_string(),
                    included: true,
                },
                PlanFeature {
                    name: "Priority Support".to_string(),
                    description: "Get help within 24 hours".to_string(),
                    included: true,
                },
                PlanFeature {
                    name: "Advanced Settings".to_string(),
                    description: "Fine-tune translation behavior".to_string(),
                    included: true,
                },
            ],
            recommended: true,
        },
        SubscriptionPlan {
            id: "enterprise".to_string(),
            name: "Enterprise".to_string(),
            price_monthly: 4999, // $49.99
            price_yearly: 49990, // $499.90
            features: vec![
                PlanFeature {
                    name: "Everything in Pro".to_string(),
                    description: "All Pro features included".to_string(),
                    included: true,
                },
                PlanFeature {
                    name: "Custom Model Hosting".to_string(),
                    description: "Host your own translation models".to_string(),
                    included: true,
                },
                PlanFeature {
                    name: "Team Collaboration".to_string(),
                    description: "Share settings with team members".to_string(),
                    included: true,
                },
                PlanFeature {
                    name: "SLA Guarantee".to_string(),
                    description: "99.9% uptime guarantee".to_string(),
                    included: true,
                },
                PlanFeature {
                    name: "Dedicated Support".to_string(),
                    description: "Direct access to the team".to_string(),
                    included: true,
                },
            ],
            recommended: false,
        },
    ]
}

/// Subscription manager for handling upgrades/downgrades
pub struct SubscriptionManager {
    subscription: Subscription,
}

impl SubscriptionManager {
    /// Create a new subscription manager
    pub fn new(subscription: Subscription) -> Self {
        Self { subscription }
    }

    /// Start a trial
    pub fn start_trial(&mut self, days: i64) {
        self.subscription = Subscription::trial(days);
    }

    /// Upgrade to Pro
    pub fn upgrade_to_pro(&mut self, subscription_id: String, customer_id: String) {
        self.subscription = Subscription::pro(subscription_id, customer_id);
    }

    /// Downgrade to Free
    pub fn downgrade_to_free(&mut self) {
        self.subscription = Subscription::free();
    }

    /// Get current subscription
    pub fn subscription(&self) -> &Subscription {
        &self.subscription
    }

    /// Check if user can use cloud features
    pub fn can_use_cloud(&self) -> bool {
        self.subscription.has_feature(Feature::CloudApis)
    }

    /// Check if feature is available
    pub fn has_feature(&self, feature: Feature) -> bool {
        self.subscription.has_feature(feature)
    }
}
