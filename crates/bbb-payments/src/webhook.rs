//! Stripe webhook handler

use async_stripe::webhook::Webhook;
use async_stripe::EventType;
use bbb_config::Subscription;
use bbb_core::SubscriptionTier;
use tracing::{info, warn};

/// Handles Stripe webhooks
pub struct WebhookHandler {
    webhook_secret: String,
}

impl WebhookHandler {
    /// Create a new webhook handler
    pub fn new(webhook_secret: impl Into<String>) -> Self {
        Self {
            webhook_secret: webhook_secret.into(),
        }
    }

    /// Handle incoming webhook
    pub async fn handle_webhook(
        &self,
        payload: &[u8],
        signature: &str,
    ) -> Result<WebhookResult, WebhookError> {
        // Verify webhook signature
        let event = Webhook::construct_event(payload, signature, &self.webhook_secret)
            .map_err(|e| WebhookError::InvalidSignature(e.to_string()))?;

        info!("Received webhook: {:?}", event.type_);

        match event.type_ {
            EventType::CheckoutSessionCompleted => self.handle_checkout_completed(&event).await,
            EventType::InvoicePaymentSucceeded => self.handle_payment_succeeded(&event).await,
            EventType::InvoicePaymentFailed => self.handle_payment_failed(&event).await,
            EventType::CustomerSubscriptionDeleted => {
                self.handle_subscription_cancelled(&event).await
            }
            _ => {
                warn!("Unhandled webhook event: {:?}", event.type_);
                Ok(WebhookResult::Ignored)
            }
        }
    }

    /// Handle checkout.session.completed
    async fn handle_checkout_completed(
        &self,
        event: &async_stripe::Event,
    ) -> Result<WebhookResult, WebhookError> {
        use async_stripe::CheckoutSession;

        let session: CheckoutSession = event
            .data
            .deserialize()
            .map_err(|e| WebhookError::DeserializeError(e.to_string()))?;

        info!("Checkout completed: {}", session.id);

        // Extract metadata
        let plan_id = session
            .metadata
            .as_ref()
            .and_then(|m| m.get("plan_id"))
            .cloned()
            .unwrap_or_default();

        let customer_id = session
            .customer
            .as_ref()
            .map(|c| c.id().to_string())
            .unwrap_or_default();

        let subscription_id = session
            .subscription
            .map(|s| s.id().to_string())
            .unwrap_or_default();

        // Determine tier
        let tier = match plan_id.as_str() {
            "pro" => SubscriptionTier::Pro,
            "enterprise" => SubscriptionTier::Enterprise,
            _ => SubscriptionTier::Free,
        };

        Ok(WebhookResult::SubscriptionCreated {
            customer_id,
            subscription_id,
            tier,
        })
    }

    /// Handle invoice.payment_succeeded
    async fn handle_payment_succeeded(
        &self,
        event: &async_stripe::Event,
    ) -> Result<WebhookResult, WebhookError> {
        info!("Payment succeeded event");
        Ok(WebhookResult::PaymentSucceeded)
    }

    /// Handle invoice.payment_failed
    async fn handle_payment_failed(
        &self,
        event: &async_stripe::Event,
    ) -> Result<WebhookResult, WebhookError> {
        warn!("Payment failed event");
        Ok(WebhookResult::PaymentFailed)
    }

    /// Handle customer.subscription.deleted
    async fn handle_subscription_cancelled(
        &self,
        event: &async_stripe::Event,
    ) -> Result<WebhookResult, WebhookError> {
        use async_stripe::Subscription;

        let subscription: Subscription = event
            .data
            .deserialize()
            .map_err(|e| WebhookError::DeserializeError(e.to_string()))?;

        info!("Subscription cancelled: {}", subscription.id);

        Ok(WebhookResult::SubscriptionCancelled {
            subscription_id: subscription.id.to_string(),
        })
    }
}

/// Result of webhook processing
#[derive(Debug, Clone)]
pub enum WebhookResult {
    /// Subscription was created
    SubscriptionCreated {
        customer_id: String,
        subscription_id: String,
        tier: SubscriptionTier,
    },
    /// Payment succeeded
    PaymentSucceeded,
    /// Payment failed
    PaymentFailed,
    /// Subscription was cancelled
    SubscriptionCancelled { subscription_id: String },
    /// Event was ignored
    Ignored,
}

/// Webhook errors
#[derive(Debug, thiserror::Error)]
pub enum WebhookError {
    #[error("Invalid signature: {0}")]
    InvalidSignature(String),
    #[error("Deserialize error: {0}")]
    DeserializeError(String),
    #[error("Processing error: {0}")]
    ProcessingError(String),
}

/// Helper function to construct a subscription from webhook data
pub fn create_subscription_from_webhook(
    customer_id: String,
    subscription_id: String,
    tier: SubscriptionTier,
) -> Subscription {
    use chrono::{Duration, Utc};

    Subscription {
        tier,
        started_at: Some(Utc::now()),
        expires_at: None, // Will be updated from Stripe
        trial_active: false,
        trial_ends_at: None,
        customer_id: Some(customer_id),
        subscription_id: Some(subscription_id),
    }
}
