# GET /v2/customers/{customerId}/subscriptions

## Extensions

| Extension | Value |
| --- | --- |
| `speakeasy-name-override` | `list` |
| `speakeasy-group` | `subscriptions` |

| | |
| --- | --- |
| **Method** | `GET` |
| **URL** | `/v2/customers/{customerId}/subscriptions` |
| **Full URL** | `https://api.mollie.com/v2/customers/{customerId}/subscriptions` |
| **Auth** | apiKey; advancedAccessToken (scopes: subscriptions.read); oAuth (scopes: subscriptions.read) |

## Input

### Query Parameters

| Parameter | Type | Required | Description |
| --- | --- | --- | --- |
| `from` | string | No | Provide an ID to start the result set from the item with the given ID and onwards. This allows you to paginate the result set. |
| `limit` | array[integer, null] (1..250) | No | The maximum number of items to return. Defaults to 50 items. |
| `sort` | string (`asc`, `desc`) | No | Used for setting the direction of the result set. Defaults to descending order, meaning the results are ordered from newest to oldest. |
| `testmode` | boolean | No | Most API credentials are specifically created for either live mode or test mode. In those cases the `testmode` query parameter must not be sent. For organization-level credentials such as OAuth access tokens, you can enable test mode by setting the `testmode` query parameter to `true`.  Test entities cannot be retrieved when the endpoint is set to live mode, and vice versa. |

## Response 200

**Response Content-Type:** `application/hal+json`

A list of subscription objects.

```jsonc
{
  "count": 5,  // integer, required, min: 0, max: 250, The number of items in this result set. If more items are available, a `_links.next` URL will be present in the result as well.  The maximum number of items per result set is controlled by the `limit` property provided in the request. The default limit is 50 items.
  "_embedded": {
    "subscriptions": [  // array of list-subscription-response, optional
      {
        "resource": "subscription",  // string, required, Indicates the response contains a subscription object. Will always contain the string `subscription` for this endpoint.
        "id": "string",  // string, required, The identifier uniquely referring to this subscription. Example: `sub_rVKGtNd6s3`.
        "mode": "live",  // string, required, enum: "live", "test", Whether this entity was created in live mode or in test mode.
        "status": "string",  // string, required
        "amount": {
          "currency": "EUR",  // string, required, A three-character ISO 4217 currency code.
          "value": "10.00"  // string, required, A string containing an exact monetary amount in the given currency.
        },
        "times": 6,  // array[integer, null], required, Total number of payments for the subscription. Once this number of payments is reached, the subscription is considered completed.  Test mode subscriptions will get canceled automatically after 10 payments.
        "timesRemaining": 5,  // array[integer, null], required, Number of payments left for the subscription.
        "interval": "2 days",  // string, required, pattern: "^\d+ (days?|weeks?|months?)$", Interval to wait between payments, for example `1 month` or `14 days`.  The maximum interval is one year (`12 months`, `52 weeks`, or `365 days`).  Possible values: `... days`, `... weeks`, `... months`.
        "startDate": "2025-01-01",  // string, required, The start date of the subscription in `YYYY-MM-DD` format.
        "nextPaymentDate": "2025-01-01",  // array[string, null], optional, The date of the next scheduled payment in `YYYY-MM-DD` format. If the subscription has been completed or canceled, this parameter will not be returned.
        "description": "Subscription of streaming channel",  // string, required, The subscription's description will be used as the description of the resulting individual payments and so showing up on the bank statement of the consumer.  \**Please note:** the description needs to be unique for the Customer in case it has multiple active subscriptions.
        "method": "paypal",  // array[string, null], required, enum: "creditcard", "directdebit", "paypal", null, The payment method used for this subscription. If omitted, any of the customer's valid mandates may be used.
        "applicationFee": {
          "amount": {
            "currency": "EUR",  // string, required, A three-character ISO 4217 currency code.
            "value": "10.00"  // string, required, A string containing an exact monetary amount in the given currency.
          },
          "description": "Platform fee"  // string, required
        },
        "metadata": null,  // any, required, Provide any data you like, for example a string or a JSON object. We will save the data alongside the entity. Whenever you fetch the entity with our API, we will also include the metadata. You can use up to approximately 1kB.
        "webhookUrl": "https://example.com/webhook",  // array[string, null], required, We will call this URL for any payment status changes of payments resulting from this subscription.  This webhook will receive **all** events for the subscription's payments. This may include payment failures as well. Be sure to verify the payment's subscription ID and its status.
        "customerId": "string",  // string, required, The customer this subscription belongs to.
        "mandateId": "mdt_5B8cwPMGnU",  // string, optional, pattern: "^mdt_.+$"
        "createdAt": "2024-03-20T09:13:37+00:00",  // string, required, The entity's date and time of creation, in [ISO 8601](https://en.wikipedia.org/wiki/ISO_8601) format.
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
          }
        }
      }
    ]
  },
  "_links": {
    "self": {
      "href": "https://...",  // string, required, The actual URL string.
      "type": "application/hal+json"  // string, required, The content type of the page or endpoint the URL points to.
    },
    "previous": {
      "href": "https://...",  // string, optional, The actual URL string.
      "type": "application/hal+json"  // string, optional, The content type of the page or endpoint the URL points to.
    },
    "next": {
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

## Response 400

**Response Content-Type:** `application/hal+json`

The request contains issues. For example, if the specified `from` value is not a
valid ID.

See [error-response](../../schemas/error-response.md)

## Response 404

**Response Content-Type:** `application/hal+json`

No entity with this ID exists.

See [error-response](../../schemas/error-response.md)

## Response 429

**Response Content-Type:** `application/hal+json`

Rate Limit has been reached.

See [error-response](../../schemas/error-response.md)
