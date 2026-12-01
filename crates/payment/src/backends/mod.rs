#[cfg(feature = "stripe")]
mod stripe;
#[cfg(feature = "stripe")]
pub use self::stripe::{Stripe, StripeSettings};

#[cfg(feature = "paypal")]
mod paypal;
#[cfg(feature = "paypal")]
pub use paypal::{PayPal, PayPalSettings};

#[cfg(feature = "adyen")]
mod adyen;
#[cfg(feature = "adyen")]
pub use adyen::{Adyen, AdyenSettings};

#[cfg(feature = "mollie")]
mod mollie;
#[cfg(feature = "mollie")]
pub use mollie::{Mollie, MollieSettings};

#[cfg(feature = "paddle")]
mod paddle;
#[cfg(feature = "paddle")]
pub use paddle::{Paddle, PaddleSettings};

#[cfg(feature = "systempay")]
mod systempay;
#[cfg(feature = "systempay")]
pub use systempay::{SystemPay, SystemPaySettings};
