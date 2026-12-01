# POST /v2/customers/{customerId}/subscriptions

## Extensions

| Extension | Value |
| --- | --- |
| `speakeasy-name-override` | `create` |
| `speakeasy-group` | `subscriptions` |

| | |
| --- | --- |
| **Method** | `POST` |
| **URL** | `/v2/customers/{customerId}/subscriptions` |
| **Full URL** | `https://api.mollie.com/v2/customers/{customerId}/subscriptions` |
| **Auth** | apiKey; advancedAccessToken (scopes: subscriptions.write); oAuth (scopes: subscriptions.write) |
| **Request Content-Type** | `application/json` |

## Input

### Payload

```jsonc
{
  "resource": "subscription",  // string, optional, Indicates the response contains a subscription object. Will always contain the string `subscription` for this endpoint.
  "id": "string",  // string, optional, The identifier uniquely referring to this subscription. Example: `sub_rVKGtNd6s3`.
  "mode": "live",  // string, optional, enum: "live", "test", Whether this entity was created in live mode or in test mode.
  "status": "string",  // string, optional
  "amount": {
    "currency": "EUR",  // string, required, A three-character ISO 4217 currency code.
    "value": "10.00"  // string, required, A string containing an exact monetary amount in the given currency.
  },
  "times": 6,  // array[integer, null], optional, Total number of payments for the subscription. Once this number of payments is reached, the subscription is considered completed.  Test mode subscriptions will get canceled automatically after 10 payments.
  "timesRemaining": 5,  // array[integer, null], optional, Number of payments left for the subscription.
  "interval": "2 days",  // string, optional, pattern: "^\d+ (days?|weeks?|months?)$", Interval to wait between payments, for example `1 month` or `14 days`.  The maximum interval is one year (`12 months`, `52 weeks`, or `365 days`).  Possible values: `... days`, `... weeks`, `... months`.
  "startDate": "2025-01-01",  // string, optional, The start date of the subscription in `YYYY-MM-DD` format.
  "nextPaymentDate": "2025-01-01",  // array[string, null], optional, The date of the next scheduled payment in `YYYY-MM-DD` format. If the subscription has been completed or canceled, this parameter will not be returned.
  "description": "Subscription of streaming channel",  // string, optional, The subscription's description will be used as the description of the resulting individual payments and so showing up on the bank statement of the consumer.  \**Please note:** the description needs to be unique for the Customer in case it has multiple active subscriptions.
  "method": "paypal",  // array[string, null], optional, enum: "creditcard", "directdebit", "paypal", null, The payment method used for this subscription. If omitted, any of the customer's valid mandates may be used.
  "applicationFee": {
    "amount": {
      "currency": "EUR",  // string, required, A three-character ISO 4217 currency code.
      "value": "10.00"  // string, required, A string containing an exact monetary amount in the given currency.
    },
    "description": "Platform fee"  // string, required
  },
  "metadata": null,  // any, optional, Provide any data you like, for example a string or a JSON object. We will save the data alongside the entity. Whenever you fetch the entity with our API, we will also include the metadata. You can use up to approximately 1kB.
  "webhookUrl": "https://example.com/webhook",  // array[string, null], optional, We will call this URL for any payment status changes of payments resulting from this subscription.  This webhook will receive **all** events for the subscription's payments. This may include payment failures as well. Be sure to verify the payment's subscription ID and its status.
  "customerId": "string",  // string, optional, The customer this subscription belongs to.
  "mandateId": "mdt_5B8cwPMGnU",  // string, optional, pattern: "^mdt_.+$"
  "createdAt": "2024-03-20T09:13:37+00:00",  // string, optional, The entity's date and time of creation, in [ISO 8601](https://en.wikipedia.org/wiki/ISO_8601) format.
  "canceledAt": "2025-01-01T13:10:19+00:00",  // array[string, null], optional, The subscription's date and time of cancellation, in ISO 8601 format. This parameter is omitted if the subscription is not canceled (yet).
  "profileId": "string",  // string, optional
  "testmode": false,  // array[boolean, null], optional, Whether to create the entity in test mode or live mode.  Most API credentials are specifically created for either live mode or test mode, in which case this parameter must not be sent. For organization-level credentials such as OAuth access tokens, you can enable test mode by setting `testmode` to `true`.
  "_links": {
    "self": {
      "href": "https://...",  // string, required, The actual URL string.
      "type": "application/hal+json"  // string, required, The content type of the page or endpoint the URL points to.
    },
    "customer": {
      "href": "https://...",  // string, required, The actual URL string.
      "type": "application/hal+json"  // string, required, The content type of the page or endpoint the URL points to.
    },
    "mandate": {
      "href": "https://...",  // string, optional, The actual URL string.
      "type": "application/hal+json"  // string, optional, The content type of the page or endpoint the URL points to.
    },
    "profile": {
      "href": "https://...",  // string, required, The actual URL string.
      "type": "application/hal+json"  // string, required, The content type of the page or endpoint the URL points to.
    },
    "payments": {
      "href": "https://...",  // string, optional, The actual URL string.
      "type": "application/hal+json"  // string, optional, The content type of the page or endpoint the URL points to.
    },
    "documentation": {
      "href": "https://...",  // string, required, The actual URL string.
      "type": "application/hal+json"  // string, required, The content type of the page or endpoint the URL points to.
    }
  }
}
```

## Response 201

**Response Content-Type:** `application/hal+json`

The newly created subscription object.

See [subscription-response](../../schemas/subscription-response.md)

## Response 404

**Response Content-Type:** `application/hal+json`

No entity with this ID exists.

See [error-response](../../schemas/error-response.md)

## Response 429

**Response Content-Type:** `application/hal+json`

Rate Limit has been reached.

See [error-response](../../schemas/error-response.md)
