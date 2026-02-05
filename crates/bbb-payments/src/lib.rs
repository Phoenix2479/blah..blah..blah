//! Stripe payment integration for blah..blah..blah

use async_stripe::{
    Client, CreateCheckoutSession, CreateCheckoutSessionLineItems, CreateCustomer, CreatePrice,
    CreateProduct, Currency, CustomerId, PriceId, ProductId,
};
use bbb_config::{Subscription, SubscriptionPlan};
use thiserror::Error;

pub mod webhook;
pub use webhook::WebhookHandler;

#[derive(Error, Debug)]
pub enum PaymentError {
    #[error("Stripe error: {0}")]
    Stripe(#[from] async_stripe::StripeError),
    #[error("Customer not found")]
    CustomerNotFound,
    #[error("Subscription not found")]
    SubscriptionNotFound,
    #[error("Invalid plan: {0}")]
    InvalidPlan(String),
    #[error("Checkout failed: {0}")]
    CheckoutFailed(String),
}

pub type Result<T> = std::result::Result<T, PaymentError>;

/// Stripe payment client
pub struct StripeClient {
    client: Client,
    api_key: String,
}

impl StripeClient {
    /// Create a new Stripe client
    pub fn new(api_key: impl Into<String>) -> Self {
        let api_key = api_key.into();
        let client = Client::new(&api_key);
        Self { client, api_key }
    }

    /// Create a new customer
    pub async fn create_customer(&self, email: &str, name: Option<&str>) -> Result<CustomerId> {
        let mut params = CreateCustomer::new();
        params.email = Some(email);
        params.name = name.map(|s| s.to_string());

        let customer = async_stripe::Customer::create(&self.client, params).await?;
        Ok(customer.id)
    }

    /// Create a checkout session for subscription
    pub async fn create_checkout_session(
        &self,
        customer_email: &str,
        plan_id: &str,
        success_url: &str,
        cancel_url: &str,
    ) -> Result<CheckoutSession> {
        // Get plan details
        let (price_id, mode) = match plan_id {
            "pro" => {
                self.get_or_create_price("Pro Plan", 999, Currency::USD)
                    .await?
            }
            "enterprise" => {
                self.get_or_create_price("Enterprise Plan", 4999, Currency::USD)
                    .await?
            }
            _ => return Err(PaymentError::InvalidPlan(plan_id.to_string())),
        };

        let mut params = CreateCheckoutSession::new(success_url, cancel_url);
        params.customer_email = Some(customer_email);
        params.mode = Some(mode);
        params.line_items = Some(vec![CreateCheckoutSessionLineItems {
            price: Some(price_id.to_string()),
            quantity: Some(1),
            ..Default::default()
        }]);
        params.metadata = Some(std::collections::HashMap::from([(
            "plan_id".to_string(),
            plan_id.to_string(),
        )]));

        let session = async_stripe::CheckoutSession::create(&self.client, params).await?;

        Ok(CheckoutSession {
            id: session.id.to_string(),
            url: session.url.unwrap_or_default(),
        })
    }

    /// Create a customer portal session
    pub async fn create_portal_session(
        &self,
        customer_id: &str,
        return_url: &str,
    ) -> Result<String> {
        let params = async_stripe::CreateBillingPortalSession {
            customer: customer_id.to_string(),
            return_url: Some(return_url.to_string()),
            ..Default::default()
        };

        let session = async_stripe::BillingPortalSession::create(&self.client, params).await?;
        Ok(session.url)
    }

    /// Cancel a subscription
    pub async fn cancel_subscription(&self, subscription_id: &str) -> Result<()> {
        let id = subscription_id
            .parse()
            .map_err(|_| PaymentError::SubscriptionNotFound)?;

        async_stripe::Subscription::cancel(
            &self.client,
            &id,
            async_stripe::CancelSubscription::default(),
        )
        .await?;

        Ok(())
    }

    /// Get subscription details
    pub async fn get_subscription(&self, subscription_id: &str) -> Result<SubscriptionInfo> {
        let id = subscription_id
            .parse()
            .map_err(|_| PaymentError::SubscriptionNotFound)?;

        let sub = async_stripe::Subscription::retrieve(&self.client, &id, &[]).await?;

        Ok(SubscriptionInfo {
            id: sub.id.to_string(),
            status: format!("{:?}", sub.status),
            current_period_end: sub.current_period_end,
            cancel_at_period_end: sub.cancel_at_period_end,
        })
    }

    /// Helper: Get or create a price
    async fn get_or_create_price(
        &self,
        product_name: &str,
        amount_cents: i64,
        currency: Currency,
    ) -> Result<(PriceId, async_stripe::CheckoutSessionMode)> {
        // In production, you'd store and reuse price IDs
        // For now, create a new product and price
        let product = async_stripe::Product::create(
            &self.client,
            CreateProduct {
                name: Some(product_name.to_string()),
                ..Default::default()
            },
        )
        .await?;

        let price = async_stripe::Price::create(
            &self.client,
            CreatePrice {
                product: Some(async_stripe::PriceProduct::Product(product.id)),
                unit_amount: Some(amount_cents),
                currency,
                recurring: Some(async_stripe::CreatePriceRecurring {
                    interval: Some(async_stripe::CreatePriceRecurringInterval::Month),
                    ..Default::default()
                }),
                ..Default::default()
            },
        )
        .await?;

        Ok((price.id, async_stripe::CheckoutSessionMode::Subscription))
    }
}

/// Checkout session result
#[derive(Debug, Clone)]
pub struct CheckoutSession {
    pub id: String,
    pub url: String,
}

/// Subscription info from Stripe
#[derive(Debug, Clone)]
pub struct SubscriptionInfo {
    pub id: String,
    pub status: String,
    pub current_period_end: i64,
    pub cancel_at_period_end: bool,
}

/// Payment manager that handles all payment operations
pub struct PaymentManager {
    stripe: StripeClient,
}

impl PaymentManager {
    pub fn new(stripe_api_key: impl Into<String>) -> Self {
        Self {
            stripe: StripeClient::new(stripe_api_key),
        }
    }

    /// Start checkout for a plan
    pub async fn start_checkout(
        &self,
        email: &str,
        plan_id: &str,
        success_url: &str,
        cancel_url: &str,
    ) -> Result<CheckoutSession> {
        self.stripe
            .create_checkout_session(email, plan_id, success_url, cancel_url)
            .await
    }

    /// Handle successful checkout
    pub async fn handle_checkout_complete(&self, session_id: &str) -> Result<Subscription> {
        // Retrieve session to get customer and subscription info
        // Then create/update local subscription
        todo!("Implement checkout completion handling")
    }

    /// Open customer portal
    pub async fn open_portal(&self, customer_id: &str, return_url: &str) -> Result<String> {
        self.stripe
            .create_portal_session(customer_id, return_url)
            .await
    }
}
