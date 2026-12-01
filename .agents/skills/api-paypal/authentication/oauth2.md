# Oauth2

Oauth 2.0 authentication

OAuth 2.0 authentication.

**Token URL:** `https://api-m.paypal.com/v1/oauth2/token`

**Scopes:**

| Scope | Description |
| --- | --- |
| `https://uri.paypal.com/services/payments/payment` | Manage payments and checkout workflow. |
| `https://uri.paypal.com/services/payments/payment/reference-transaction` | Permission to initiate reference transaction |
| `https://uri.paypal.com/services/payments/initiatepayment` | Initiates payments and checkout workflows. |
| `https://uri.paypal.com/services/payments/orders/deprecating-jssdk-migration-for-limited-merchants` | Allows client-side integration on Create, Get, Patch, Authorize & Capture Order endpoints. |
| `https://uri.paypal.com/services/payments/orders/client_sdk_orders_api` | Enables secure client-side integration on confirm payment source endpoint |
| `https://uri.paypal.com/services/payments/orders/provision-card` | Manage card provisioning merchants. |

```http
GET /example HTTP/1.1
Authorization: Bearer <access_token>
```
