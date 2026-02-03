# Subscription System

## Overview

The subscription system for blah..blah..blah is designed to be simple, transparent, and user-friendly. Users can:

- Use local models for free (completely offline)
- Upgrade to Pro for cloud API integration
- Bring their own API keys (we don't mark up API costs)
- Cancel anytime

## Subscription Tiers

### Free
- **Cost**: $0
- **Features**:
  - Local Whisper transcription
  - Local NLLB translation
  - Local Piper TTS
  - Browser extension
  - Desktop app
  - Community support

### Pro - $9.99/month or $99.90/year
- **Features**:
  - Everything in Free
  - Cloud API integration (bring your own keys)
    - OpenAI Whisper
    - DeepL Translation
    - ElevenLabs TTS
  - Priority support (24h response)
  - Advanced settings
  - Custom hotkeys
  - 7-day free trial

### Enterprise - $49.99/month or $499.90/year
- **Features**:
  - Everything in Pro
  - Custom model hosting
  - Team collaboration
  - SLA guarantee (99.9%)
  - Dedicated support
  - Custom integrations

## Technical Implementation

### Backend (Rust)

The subscription state is managed in `bbb-config`:

```rust
pub struct Subscription {
    pub tier: SubscriptionTier,
    pub started_at: Option<DateTime<Utc>>,
    pub expires_at: Option<DateTime<Utc>>,
    pub trial_active: bool,
    pub trial_ends_at: Option<DateTime<Utc>>,
    pub customer_id: Option<String>,
    pub subscription_id: Option<String>,
}
```

### Payment Processing

We use Stripe for payment processing:

1. **Checkout Flow**:
   - User clicks "Upgrade" in app
   - App calls backend to create Stripe Checkout session
   - User completes payment on Stripe
   - Stripe webhook updates subscription status
   - App receives updated subscription

2. **Webhook Events**:
   - `checkout.session.completed` - New subscription
   - `invoice.payment_succeeded` - Renewed subscription
   - `customer.subscription.deleted` - Cancelled subscription
   - `invoice.payment_failed` - Payment issue

### Feature Gates

Features are gated by subscription tier:

```rust
impl SubscriptionTier {
    pub fn has_feature(&self, feature: Feature) -> bool {
        match (self, feature) {
            (_, Feature::LocalModels) => true,  // Always available
            (SubscriptionTier::Free, Feature::CloudApis) => false,
            (_, Feature::CloudApis) => true,
            // ... etc
        }
    }
}
```

### Trial System

- 7-day free trial for Pro features
- No credit card required to start
- Trial converts to paid or downgrades to Free automatically
- One trial per user (based on device/installation)

## Security Considerations

1. **API Keys**: User API keys are never stored on our servers
   - Desktop: Stored in OS keychain
   - Extension: Stored in browser's secure storage
   
2. **Subscription Verification**: 
   - Local validation for offline use
   - Periodic online verification (weekly)
   - Grace period if verification fails

3. **Privacy**:
   - No tracking of translation content
   - Minimal telemetry (opt-in)
   - Anonymous subscription analytics

## Future Enhancements

- Team/organization plans
- Usage-based pricing option
- Educational discounts
- Open source contributor discounts
