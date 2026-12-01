# GET /v2/payments/{paymentId}/refunds

## Extensions

| Extension | Value |
| --- | --- |
| `speakeasy-name-override` | `list` |
| `speakeasy-group` | `refunds` |

| | |
| --- | --- |
| **Method** | `GET` |
| **URL** | `/v2/payments/{paymentId}/refunds` |
| **Full URL** | `https://api.mollie.com/v2/payments/{paymentId}/refunds` |
| **Auth** | apiKey; advancedAccessToken (scopes: refunds.read); oAuth (scopes: refunds.read) |

## Input

### Query Parameters

| Parameter | Type | Required | Description |
| --- | --- | --- | --- |
| `from` | string | No | Provide an ID to start the result set from the item with the given ID and onwards. This allows you to paginate the result set. |
| `limit` | array[integer, null] (1..250) | No | The maximum number of items to return. Defaults to 50 items. |
| `embed` | array[string, null] | No | This endpoint allows embedding related API items by appending the following values via the `embed` query string parameter. |
| `testmode` | boolean | No | Most API credentials are specifically created for either live mode or test mode. In those cases the `testmode` query parameter must not be sent. For organization-level credentials such as OAuth access tokens, you can enable test mode by setting the `testmode` query parameter to `true`.  Test entities cannot be retrieved when the endpoint is set to live mode, and vice versa. |

## Response 200

**Response Content-Type:** `application/hal+json`

A list of refund objects. For a complete reference of the refund object, refer
to the [Get refund endpoint](get-refund) documentation.

```jsonc
{
  "count": 5,  // integer, required, min: 0, max: 250, The number of items in this result set. If more items are available, a `_links.next` URL will be present in the result as well.  The maximum number of items per result set is controlled by the `limit` property provided in the request. The default limit is 50 items.
  "_embedded": {
    "refunds": [  // array of list-refund-response, required
      {
        "resource": "refund",  // string, required, Indicates the response contains a refund object. Will always contain the string `refund` for this endpoint.
        "id": "string",  // string, required, The identifier uniquely referring to this refund. Mollie assigns this identifier at refund creation time. Mollie will always refer to the refund by this ID. Example: `re_4qqhO89gsT`.
        "mode": "live",  // string, required, enum: "live", "test", Whether this entity was created in live mode or in test mode.
        "description": "Refunding a Chess Board",  // array[string, null], required, maxLength: 255, The description of the refund that may be shown to your customer, depending on the payment method used.
        "amount": {
          "currency": "EUR",  // string, required, A three-character ISO 4217 currency code.
          "value": "10.00"  // string, required, A string containing an exact monetary amount in the given currency.
        },
        "metadata": null,  // any, required, Provide any data you like, for example a string or a JSON object. We will save the data alongside the entity. Whenever you fetch the entity with our API, we will also include the metadata. You can use up to approximately 1kB.
        "paymentId": "string",  // string, required, The unique identifier of the payment this refund was created for. The full payment object can be retrieved via the payment URL in the `_links` object.
        "settlementId": "string",  // array[string, null], optional, The identifier referring to the settlement this refund was settled with. This field is omitted if the refund is not settled (yet).
        "status": "string",  // string, required
        "createdAt": "2024-03-20T09:13:37+00:00",  // string, required, The entity's date and time of creation, in [ISO 8601](https://en.wikipedia.org/wiki/ISO_8601) format.
        "externalReference": {
          "type": "acquirer-reference",  // string, optional, enum: "acquirer-reference", Specifies the reference type
          "id": 123456789012345  // string, optional, Unique reference from the payment provider
        },
        "reverseRouting": false,  // array[boolean, null], optional, \*This feature is only available to marketplace operators.*  With Mollie Connect you can charge fees on payments that your app is processing on behalf of other Mollie merchants, by providing the `routing` object during [payment creation](create-payment).  When creating refunds for these *routed* payments, by default the full amount is deducted from your balance.  If you want to pull back the funds that were routed to the connected merchant(s), you can set this parameter to `true` when issuing a full refund.  For more fine-grained control and for partial refunds, use the `routingReversals` parameter instead.
        "routingReversals": [  // array of object, optional
          {
            "amount": {
              "currency": "EUR",  // string, required, A three-character ISO 4217 currency code.
              "value": "10.00"  // string, required, A string containing an exact monetary amount in the given currency.
            },
            "source": {
              "type": "string",  // string, optional
              "organizationId": "org_1234567"  // string, optional, pattern: "^org_.+$"
            }
          }
        ],
        "testmode": false,  // array[boolean, null], optional, Whether to create the entity in test mode or live mode.  Most API credentials are specifically created for either live mode or test mode, in which case this parameter must not be sent. For organization-level credentials such as OAuth access tokens, you can enable test mode by setting `testmode` to `true`.
        "_links": {
          "self": {
            "href": "https://...",  // string, required, The actual URL string.
            "type": "application/hal+json"  // string, required, The content type of the page or endpoint the URL points to.
          },
          "payment": {
            "href": "https://...",  // string, required, The actual URL string.
            "type": "application/hal+json"  // string, required, The content type of the page or endpoint the URL points to.
          },
          "settlement": {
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
