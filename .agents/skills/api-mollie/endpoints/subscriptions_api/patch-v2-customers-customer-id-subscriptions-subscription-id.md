# PATCH /v2/customers/{customerId}/subscriptions/{subscriptionId}

## Extensions

| Extension | Value |
| --- | --- |
| `speakeasy-name-override` | `update` |
| `speakeasy-group` | `subscriptions` |

| | |
| --- | --- |
| **Method** | `PATCH` |
| **URL** | `/v2/customers/{customerId}/subscriptions/{subscriptionId}` |
| **Full URL** | `https://api.mollie.com/v2/customers/{customerId}/subscriptions/{subscriptionId}` |
| **Auth** | apiKey; advancedAccessToken (scopes: subscriptions.write); oAuth (scopes: subscriptions.write) |
| **Request Content-Type** | `application/json` |

## Input

### Payload

```jsonc
{
  "amount": {
    "currency": "EUR",  // string, required, A three-character ISO 4217 currency code.
    "value": "10.00"  // string, required, A string containing an exact monetary amount in the given currency.
  },
  "description": "Subscription of streaming channel",  // string, optional, The subscription's description will be used as the description of the resulting individual payments and so showing up on the bank statement of the consumer.  \**Please note:** the description needs to be unique for the Customer in case it has multiple active subscriptions.
  "interval": "1 months",  // string, optional, pattern: "^\d+ (days?|weeks?|months?)$", Interval to wait between payments, for example `1 month` or `14 days`.  The maximum interval is one year (`12 months`, `52 weeks`, or `365 days`).  Possible values: `... days`, `... weeks`, `... months`.
  "startDate": "2025-01-01",  // string, optional, The start date of the subscription in `YYYY-MM-DD` format.
  "times": 6,  // integer, optional, Total number of payments for the subscription. Once this number of payments is reached, the subscription is considered completed.  Test mode subscriptions will get canceled automatically after 10 payments.
  "metadata": null,  // any, optional, Provide any data you like, for example a string or a JSON object. We will save the data alongside the entity. Whenever you fetch the entity with our API, we will also include the metadata. You can use up to approximately 1kB.
  "webhookUrl": "https://example.com/webhook",  // string, optional, We will call this URL for any payment status changes of payments resulting from this subscription.  This webhook will receive **all** events for the subscription's payments. This may include payment failures as well. Be sure to verify the payment's subscription ID and its status.
  "mandateId": "mdt_5B8cwPMGnU",  // string, optional, pattern: "^mdt_.+$"
  "testmode": false  // boolean, optional, Whether the entity was created in test mode or live mode. This field does not update the mode of the entity.  Most API credentials are specifically created for either live mode or test mode, in which case this parameter must not be sent. For organization-level credentials such as OAuth access tokens, you can enable test mode by setting `testmode` to `true`.
}
```

## Response 200

**Response Content-Type:** `application/hal+json`

The updated subscription object.

See [subscription-response](../../schemas/subscription-response.md)

## Response 404

**Response Content-Type:** `application/hal+json`

No entity with this ID exists.

See [error-response](../../schemas/error-response.md)

## Response 429

**Response Content-Type:** `application/hal+json`

Rate Limit has been reached.

See [error-response](../../schemas/error-response.md)
