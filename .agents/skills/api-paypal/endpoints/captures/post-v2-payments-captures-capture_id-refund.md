# POST /v2/payments/captures/{capture_id}/refund

| | |
| --- | --- |
| **Method** | `POST` |
| **URL** | `/v2/payments/captures/{capture_id}/refund` |
| **Full URL** | `https://api-m.paypal.com/v2/payments/captures/{capture_id}/refund` |
| **Auth** | Oauth2 (scopes: <https://uri.paypal.com/services/payments/refund>) |
| **Request Content-Type** | `application/json` |

## Input

### Path Parameters

| Parameter | Type | Required | Description |
| --- | --- | --- | --- |
| `capture_id` | string (max_len:2147483647) | Yes | The PayPal-generated ID for the captured payment to refund. |

### Payload

```jsonc
{
  "amount": {
    "currency_code": "string",  // string, required, minLength: 3, maxLength: 3, pattern: "^[\S\s]*$", The [three-character ISO-4217 currency code](/api/rest/reference/currency-codes/) that identifies the currency.
    "value": "string"  // string, required, minLength: 0, maxLength: 32, pattern: "^((-?[0-9]+)|(-?([0-9]+)?[.][0-9]+))$", The value, which might be:<ul><li>An integer for currencies like `JPY` that are not typically fractional.</li><li>A decimal fraction for currencies like `TND` that are subdivided into thousandths.</li></ul>For the required number of decimal places for a currency code, see [Currency Codes](/api/rest/reference/currency-codes/).
  },
  "custom_id": "string",  // string, optional, minLength: 1, maxLength: 127, pattern: "^.*$", The API caller-provided external ID. Used to reconcile API caller-initiated transactions with PayPal transactions. Appears in transaction and settlement reports. The pattern is defined by an external party and supports Unicode.
  "invoice_id": "string",  // string, optional, minLength: 1, maxLength: 127, pattern: "^.*$", The API caller-provided external invoice ID for this order. The pattern is defined by an external party and supports Unicode.
  "note_to_payer": "string",  // string, optional, minLength: 1, maxLength: 255, pattern: "^.*$", The reason for the refund. Appears in both the payer's transaction history and the emails that the payer receives. The pattern is defined by an external party and supports Unicode.
  "payment_instruction": {
    "platform_fees": [  // array of object, optional
      {
        "amount": {
          "currency_code": "string",  // string, required, minLength: 3, maxLength: 3, pattern: "^[\S\s]*$", The [three-character ISO-4217 currency code](/api/rest/reference/currency-codes/) that identifies the currency.
          "value": "string"  // string, required, minLength: 0, maxLength: 32, pattern: "^((-?[0-9]+)|(-?([0-9]+)?[.][0-9]+))$", The value, which might be:<ul><li>An integer for currencies like `JPY` that are not typically fractional.</li><li>A decimal fraction for currencies like `TND` that are subdivided into thousandths.</li></ul>For the required number of decimal places for a currency code, see [Currency Codes](/api/rest/reference/currency-codes/).
        },
        "payee": {
          "email_address": "string",  // string, optional
          "merchant_id": "string"  // string, optional
        }
      }
    ]
  }
}
```

## Response 200

**Response Content-Type:** `application/json`

A successful request returns the HTTP `200 OK` status code and a JSON response
body that shows refund details.

See [payments_payment.refund](../../schemas/payments_payment.refund.md)

## Response 201

**Response Content-Type:** `application/json`

A successful request returns the HTTP `201 Created` status code and a JSON
response body that shows refund details.

See [payments_payment.refund](../../schemas/payments_payment.refund.md)

## Response 400

**Response Content-Type:** `application/json`

The request failed because it is not well-formed or is syntactically incorrect
or violates schema.

```jsonc
{
  "name": "string",  // string, required, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The human-readable, unique name of the error.
  "message": "string",  // string, required, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The message that describes the error.
  "debug_id": "string",  // string, required, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The PayPal internal ID. Used for correlation purposes.
  "details": [  // array of object, optional
    {
      "field": "string",  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The field that caused the error. If this field is in the body, set this value to the field's JSON pointer value. Required for client-side errors.
      "value": "string",  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The value of the field that caused the error.
      "location": "body",  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The location of the field that caused the error. Value is `body`, `path`, or `query`.
      "issue": "string",  // string, required, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The unique, fine-grained application-level error code.
      "links": [  // array of object, optional
        {
          "href": "string",  // string, required, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The complete target URL. To make the related call, combine the method with this [URI Template-formatted](https://tools.ietf.org/html/rfc6570) link. For pre-processing, include the `$`, `(`, and `)` characters. The `href` is the key HATEOAS component that links a completed call with a subsequent call.
          "rel": "string",  // string, required, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The [link relation type](https://tools.ietf.org/html/rfc5988#section-4), which serves as an ID for a link that unambiguously describes the semantics of the link. See [Link Relations](https://www.iana.org/assignments/link-relations/link-relations.xhtml).
          "method": "GET",  // string, optional, enum: "GET", "POST", "PUT", "DELETE", "HEAD", "CONNECT", "OPTIONS", "PATCH", The HTTP method required to make the related call.
          "title": "string",  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The link title.
          "mediaType": "string",  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The media type, as defined by [RFC 2046](https://www.ietf.org/rfc/rfc2046.txt). Describes the link target.
          "encType": "application/json",  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The media type in which to submit the request data.
          "schema": {
            "additionalItems": null,  // object, optional, Any additional items.
            "dependencies": null,  // object, optional, The dependencies.
            "items": null,  // object, optional, An item.
            "definitions": null,  // object, optional, Definitions.
            "patternProperties": null,  // object, optional, The pattern properties.
            "properties": null,  // object, optional, The properties.
            "allOf": [  // array of object, optional
              null
            ],
            "anyOf": [  // array of object, optional
              null
            ],
            "oneOf": [  // array of object, optional
              null
            ],
            "not": null,  // object, optional, Not.
            "links": [  // array of object, optional
              null
            ],
            "fragmentResolution": "string",  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The fragment resolution.
            "media": {
              "type": "string",  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The media type. See [Multipurpose Internet Mail Extensions (MIME) Part Two: Media Types](https://tools.ietf.org/html/rfc2046).
              "binaryEncoding": "string"  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The content-encoding scheme. See [Multipurpose Internet Mail Extensions (MIME) Part One: Format of Internet Message Bodies](https://tools.ietf.org/html/rfc2045).
            },
            "pathStart": "string"  // string, format: uri, optional, minLength: 0, maxLength: 2147483647, To apply this schema to the instances' URIs, start the URIs with this value.
          },
          "targetSchema": {
            "additionalItems": null,  // object, optional, Any additional items.
            "dependencies": null,  // object, optional, The dependencies.
            "items": null,  // object, optional, An item.
            "definitions": null,  // object, optional, Definitions.
            "patternProperties": null,  // object, optional, The pattern properties.
            "properties": null,  // object, optional, The properties.
            "allOf": [  // array of object, optional
              null
            ],
            "anyOf": [  // array of object, optional
              null
            ],
            "oneOf": [  // array of object, optional
              null
            ],
            "not": null,  // object, optional, Not.
            "links": [  // array of object, optional
              null
            ],
            "fragmentResolution": "string",  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The fragment resolution.
            "media": {
              "type": "string",  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The media type. See [Multipurpose Internet Mail Extensions (MIME) Part Two: Media Types](https://tools.ietf.org/html/rfc2046).
              "binaryEncoding": "string"  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The content-encoding scheme. See [Multipurpose Internet Mail Extensions (MIME) Part One: Format of Internet Message Bodies](https://tools.ietf.org/html/rfc2045).
            },
            "pathStart": "string"  // string, format: uri, optional, minLength: 0, maxLength: 2147483647, To apply this schema to the instances' URIs, start the URIs with this value.
          }
        }
      ],
      "description": "string"  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The human-readable description for an issue. The description can change over the lifetime of an API, so clients must not depend on this value.
    }
  ],
  "links": [  // array of object, optional
    {
      "href": "string",  // string, required, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The complete target URL. To make the related call, combine the method with this [URI Template-formatted](https://tools.ietf.org/html/rfc6570) link. For pre-processing, include the `$`, `(`, and `)` characters. The `href` is the key HATEOAS component that links a completed call with a subsequent call.
      "rel": "string",  // string, required, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The [link relation type](https://tools.ietf.org/html/rfc5988#section-4), which serves as an ID for a link that unambiguously describes the semantics of the link. See [Link Relations](https://www.iana.org/assignments/link-relations/link-relations.xhtml).
      "method": "GET",  // string, optional, enum: "GET", "POST", "PUT", "DELETE", "HEAD", "CONNECT", "OPTIONS", "PATCH", The HTTP method required to make the related call.
      "title": "string",  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The link title.
      "mediaType": "string",  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The media type, as defined by [RFC 2046](https://www.ietf.org/rfc/rfc2046.txt). Describes the link target.
      "encType": "application/json",  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The media type in which to submit the request data.
      "schema": {
        "additionalItems": null,  // object, optional, Any additional items.
        "dependencies": null,  // object, optional, The dependencies.
        "items": null,  // object, optional, An item.
        "definitions": null,  // object, optional, Definitions.
        "patternProperties": null,  // object, optional, The pattern properties.
        "properties": null,  // object, optional, The properties.
        "allOf": [  // array of object, optional
          null
        ],
        "anyOf": [  // array of object, optional
          null
        ],
        "oneOf": [  // array of object, optional
          null
        ],
        "not": null,  // object, optional, Not.
        "links": [  // array of object, optional
          null
        ],
        "fragmentResolution": "string",  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The fragment resolution.
        "media": {
          "type": "string",  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The media type. See [Multipurpose Internet Mail Extensions (MIME) Part Two: Media Types](https://tools.ietf.org/html/rfc2046).
          "binaryEncoding": "string"  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The content-encoding scheme. See [Multipurpose Internet Mail Extensions (MIME) Part One: Format of Internet Message Bodies](https://tools.ietf.org/html/rfc2045).
        },
        "pathStart": "string"  // string, format: uri, optional, minLength: 0, maxLength: 2147483647, To apply this schema to the instances' URIs, start the URIs with this value.
      },
      "targetSchema": {
        "additionalItems": null,  // object, optional, Any additional items.
        "dependencies": null,  // object, optional, The dependencies.
        "items": null,  // object, optional, An item.
        "definitions": null,  // object, optional, Definitions.
        "patternProperties": null,  // object, optional, The pattern properties.
        "properties": null,  // object, optional, The properties.
        "allOf": [  // array of object, optional
          null
        ],
        "anyOf": [  // array of object, optional
          null
        ],
        "oneOf": [  // array of object, optional
          null
        ],
        "not": null,  // object, optional, Not.
        "links": [  // array of object, optional
          null
        ],
        "fragmentResolution": "string",  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The fragment resolution.
        "media": {
          "type": "string",  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The media type. See [Multipurpose Internet Mail Extensions (MIME) Part Two: Media Types](https://tools.ietf.org/html/rfc2046).
          "binaryEncoding": "string"  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The content-encoding scheme. See [Multipurpose Internet Mail Extensions (MIME) Part One: Format of Internet Message Bodies](https://tools.ietf.org/html/rfc2045).
        },
        "pathStart": "string"  // string, format: uri, optional, minLength: 0, maxLength: 2147483647, To apply this schema to the instances' URIs, start the URIs with this value.
      }
    }
  ]
}
```

## Response 401

**Response Content-Type:** `application/json`

Unauthorized.

See [error](../../schemas/error.md)

## Response 403

**Response Content-Type:** `application/json`

Forbidden.

See [error](../../schemas/error.md)

## Response 404

**Response Content-Type:** `application/json`

Not Found.

See [error](../../schemas/error.md)

## Response 409

**Response Content-Type:** `application/json`

The request failed because a previous call for the given resource is in
progress.

```jsonc
{
  "name": "string",  // string, required, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The human-readable, unique name of the error.
  "message": "string",  // string, required, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The message that describes the error.
  "debug_id": "string",  // string, required, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The PayPal internal ID. Used for correlation purposes.
  "details": [  // array of object, optional
    {
      "field": "string",  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The field that caused the error. If this field is in the body, set this value to the field's JSON pointer value. Required for client-side errors.
      "value": "string",  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The value of the field that caused the error.
      "location": "body",  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The location of the field that caused the error. Value is `body`, `path`, or `query`.
      "issue": "string",  // string, required, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The unique, fine-grained application-level error code.
      "links": [  // array of object, optional
        {
          "href": "string",  // string, required, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The complete target URL. To make the related call, combine the method with this [URI Template-formatted](https://tools.ietf.org/html/rfc6570) link. For pre-processing, include the `$`, `(`, and `)` characters. The `href` is the key HATEOAS component that links a completed call with a subsequent call.
          "rel": "string",  // string, required, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The [link relation type](https://tools.ietf.org/html/rfc5988#section-4), which serves as an ID for a link that unambiguously describes the semantics of the link. See [Link Relations](https://www.iana.org/assignments/link-relations/link-relations.xhtml).
          "method": "GET",  // string, optional, enum: "GET", "POST", "PUT", "DELETE", "HEAD", "CONNECT", "OPTIONS", "PATCH", The HTTP method required to make the related call.
          "title": "string",  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The link title.
          "mediaType": "string",  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The media type, as defined by [RFC 2046](https://www.ietf.org/rfc/rfc2046.txt). Describes the link target.
          "encType": "application/json",  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The media type in which to submit the request data.
          "schema": {
            "additionalItems": null,  // object, optional, Any additional items.
            "dependencies": null,  // object, optional, The dependencies.
            "items": null,  // object, optional, An item.
            "definitions": null,  // object, optional, Definitions.
            "patternProperties": null,  // object, optional, The pattern properties.
            "properties": null,  // object, optional, The properties.
            "allOf": [  // array of object, optional
              null
            ],
            "anyOf": [  // array of object, optional
              null
            ],
            "oneOf": [  // array of object, optional
              null
            ],
            "not": null,  // object, optional, Not.
            "links": [  // array of object, optional
              null
            ],
            "fragmentResolution": "string",  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The fragment resolution.
            "media": {
              "type": "string",  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The media type. See [Multipurpose Internet Mail Extensions (MIME) Part Two: Media Types](https://tools.ietf.org/html/rfc2046).
              "binaryEncoding": "string"  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The content-encoding scheme. See [Multipurpose Internet Mail Extensions (MIME) Part One: Format of Internet Message Bodies](https://tools.ietf.org/html/rfc2045).
            },
            "pathStart": "string"  // string, format: uri, optional, minLength: 0, maxLength: 2147483647, To apply this schema to the instances' URIs, start the URIs with this value.
          },
          "targetSchema": {
            "additionalItems": null,  // object, optional, Any additional items.
            "dependencies": null,  // object, optional, The dependencies.
            "items": null,  // object, optional, An item.
            "definitions": null,  // object, optional, Definitions.
            "patternProperties": null,  // object, optional, The pattern properties.
            "properties": null,  // object, optional, The properties.
            "allOf": [  // array of object, optional
              null
            ],
            "anyOf": [  // array of object, optional
              null
            ],
            "oneOf": [  // array of object, optional
              null
            ],
            "not": null,  // object, optional, Not.
            "links": [  // array of object, optional
              null
            ],
            "fragmentResolution": "string",  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The fragment resolution.
            "media": {
              "type": "string",  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The media type. See [Multipurpose Internet Mail Extensions (MIME) Part Two: Media Types](https://tools.ietf.org/html/rfc2046).
              "binaryEncoding": "string"  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The content-encoding scheme. See [Multipurpose Internet Mail Extensions (MIME) Part One: Format of Internet Message Bodies](https://tools.ietf.org/html/rfc2045).
            },
            "pathStart": "string"  // string, format: uri, optional, minLength: 0, maxLength: 2147483647, To apply this schema to the instances' URIs, start the URIs with this value.
          }
        }
      ],
      "description": "string"  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The human-readable description for an issue. The description can change over the lifetime of an API, so clients must not depend on this value.
    }
  ],
  "links": [  // array of object, optional
    {
      "href": "string",  // string, required, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The complete target URL. To make the related call, combine the method with this [URI Template-formatted](https://tools.ietf.org/html/rfc6570) link. For pre-processing, include the `$`, `(`, and `)` characters. The `href` is the key HATEOAS component that links a completed call with a subsequent call.
      "rel": "string",  // string, required, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The [link relation type](https://tools.ietf.org/html/rfc5988#section-4), which serves as an ID for a link that unambiguously describes the semantics of the link. See [Link Relations](https://www.iana.org/assignments/link-relations/link-relations.xhtml).
      "method": "GET",  // string, optional, enum: "GET", "POST", "PUT", "DELETE", "HEAD", "CONNECT", "OPTIONS", "PATCH", The HTTP method required to make the related call.
      "title": "string",  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The link title.
      "mediaType": "string",  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The media type, as defined by [RFC 2046](https://www.ietf.org/rfc/rfc2046.txt). Describes the link target.
      "encType": "application/json",  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The media type in which to submit the request data.
      "schema": {
        "additionalItems": null,  // object, optional, Any additional items.
        "dependencies": null,  // object, optional, The dependencies.
        "items": null,  // object, optional, An item.
        "definitions": null,  // object, optional, Definitions.
        "patternProperties": null,  // object, optional, The pattern properties.
        "properties": null,  // object, optional, The properties.
        "allOf": [  // array of object, optional
          null
        ],
        "anyOf": [  // array of object, optional
          null
        ],
        "oneOf": [  // array of object, optional
          null
        ],
        "not": null,  // object, optional, Not.
        "links": [  // array of object, optional
          null
        ],
        "fragmentResolution": "string",  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The fragment resolution.
        "media": {
          "type": "string",  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The media type. See [Multipurpose Internet Mail Extensions (MIME) Part Two: Media Types](https://tools.ietf.org/html/rfc2046).
          "binaryEncoding": "string"  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The content-encoding scheme. See [Multipurpose Internet Mail Extensions (MIME) Part One: Format of Internet Message Bodies](https://tools.ietf.org/html/rfc2045).
        },
        "pathStart": "string"  // string, format: uri, optional, minLength: 0, maxLength: 2147483647, To apply this schema to the instances' URIs, start the URIs with this value.
      },
      "targetSchema": {
        "additionalItems": null,  // object, optional, Any additional items.
        "dependencies": null,  // object, optional, The dependencies.
        "items": null,  // object, optional, An item.
        "definitions": null,  // object, optional, Definitions.
        "patternProperties": null,  // object, optional, The pattern properties.
        "properties": null,  // object, optional, The properties.
        "allOf": [  // array of object, optional
          null
        ],
        "anyOf": [  // array of object, optional
          null
        ],
        "oneOf": [  // array of object, optional
          null
        ],
        "not": null,  // object, optional, Not.
        "links": [  // array of object, optional
          null
        ],
        "fragmentResolution": "string",  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The fragment resolution.
        "media": {
          "type": "string",  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The media type. See [Multipurpose Internet Mail Extensions (MIME) Part Two: Media Types](https://tools.ietf.org/html/rfc2046).
          "binaryEncoding": "string"  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The content-encoding scheme. See [Multipurpose Internet Mail Extensions (MIME) Part One: Format of Internet Message Bodies](https://tools.ietf.org/html/rfc2045).
        },
        "pathStart": "string"  // string, format: uri, optional, minLength: 0, maxLength: 2147483647, To apply this schema to the instances' URIs, start the URIs with this value.
      }
    }
  ]
}
```

## Response 422

**Response Content-Type:** `application/json`

The request failed because it either is semantically incorrect or failed
business validation.

```jsonc
{
  "name": "string",  // string, required, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The human-readable, unique name of the error.
  "message": "string",  // string, required, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The message that describes the error.
  "debug_id": "string",  // string, required, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The PayPal internal ID. Used for correlation purposes.
  "details": [  // array of object, optional
    {
      "field": "string",  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The field that caused the error. If this field is in the body, set this value to the field's JSON pointer value. Required for client-side errors.
      "value": "string",  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The value of the field that caused the error.
      "location": "body",  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The location of the field that caused the error. Value is `body`, `path`, or `query`.
      "issue": "string",  // string, required, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The unique, fine-grained application-level error code.
      "links": [  // array of object, optional
        {
          "href": "string",  // string, required, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The complete target URL. To make the related call, combine the method with this [URI Template-formatted](https://tools.ietf.org/html/rfc6570) link. For pre-processing, include the `$`, `(`, and `)` characters. The `href` is the key HATEOAS component that links a completed call with a subsequent call.
          "rel": "string",  // string, required, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The [link relation type](https://tools.ietf.org/html/rfc5988#section-4), which serves as an ID for a link that unambiguously describes the semantics of the link. See [Link Relations](https://www.iana.org/assignments/link-relations/link-relations.xhtml).
          "method": "GET",  // string, optional, enum: "GET", "POST", "PUT", "DELETE", "HEAD", "CONNECT", "OPTIONS", "PATCH", The HTTP method required to make the related call.
          "title": "string",  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The link title.
          "mediaType": "string",  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The media type, as defined by [RFC 2046](https://www.ietf.org/rfc/rfc2046.txt). Describes the link target.
          "encType": "application/json",  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The media type in which to submit the request data.
          "schema": {
            "additionalItems": null,  // object, optional, Any additional items.
            "dependencies": null,  // object, optional, The dependencies.
            "items": null,  // object, optional, An item.
            "definitions": null,  // object, optional, Definitions.
            "patternProperties": null,  // object, optional, The pattern properties.
            "properties": null,  // object, optional, The properties.
            "allOf": [  // array of object, optional
              null
            ],
            "anyOf": [  // array of object, optional
              null
            ],
            "oneOf": [  // array of object, optional
              null
            ],
            "not": null,  // object, optional, Not.
            "links": [  // array of object, optional
              null
            ],
            "fragmentResolution": "string",  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The fragment resolution.
            "media": {
              "type": "string",  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The media type. See [Multipurpose Internet Mail Extensions (MIME) Part Two: Media Types](https://tools.ietf.org/html/rfc2046).
              "binaryEncoding": "string"  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The content-encoding scheme. See [Multipurpose Internet Mail Extensions (MIME) Part One: Format of Internet Message Bodies](https://tools.ietf.org/html/rfc2045).
            },
            "pathStart": "string"  // string, format: uri, optional, minLength: 0, maxLength: 2147483647, To apply this schema to the instances' URIs, start the URIs with this value.
          },
          "targetSchema": {
            "additionalItems": null,  // object, optional, Any additional items.
            "dependencies": null,  // object, optional, The dependencies.
            "items": null,  // object, optional, An item.
            "definitions": null,  // object, optional, Definitions.
            "patternProperties": null,  // object, optional, The pattern properties.
            "properties": null,  // object, optional, The properties.
            "allOf": [  // array of object, optional
              null
            ],
            "anyOf": [  // array of object, optional
              null
            ],
            "oneOf": [  // array of object, optional
              null
            ],
            "not": null,  // object, optional, Not.
            "links": [  // array of object, optional
              null
            ],
            "fragmentResolution": "string",  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The fragment resolution.
            "media": {
              "type": "string",  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The media type. See [Multipurpose Internet Mail Extensions (MIME) Part Two: Media Types](https://tools.ietf.org/html/rfc2046).
              "binaryEncoding": "string"  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The content-encoding scheme. See [Multipurpose Internet Mail Extensions (MIME) Part One: Format of Internet Message Bodies](https://tools.ietf.org/html/rfc2045).
            },
            "pathStart": "string"  // string, format: uri, optional, minLength: 0, maxLength: 2147483647, To apply this schema to the instances' URIs, start the URIs with this value.
          }
        }
      ],
      "description": "string"  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The human-readable description for an issue. The description can change over the lifetime of an API, so clients must not depend on this value.
    }
  ],
  "links": [  // array of object, optional
    {
      "href": "string",  // string, required, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The complete target URL. To make the related call, combine the method with this [URI Template-formatted](https://tools.ietf.org/html/rfc6570) link. For pre-processing, include the `$`, `(`, and `)` characters. The `href` is the key HATEOAS component that links a completed call with a subsequent call.
      "rel": "string",  // string, required, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The [link relation type](https://tools.ietf.org/html/rfc5988#section-4), which serves as an ID for a link that unambiguously describes the semantics of the link. See [Link Relations](https://www.iana.org/assignments/link-relations/link-relations.xhtml).
      "method": "GET",  // string, optional, enum: "GET", "POST", "PUT", "DELETE", "HEAD", "CONNECT", "OPTIONS", "PATCH", The HTTP method required to make the related call.
      "title": "string",  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The link title.
      "mediaType": "string",  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The media type, as defined by [RFC 2046](https://www.ietf.org/rfc/rfc2046.txt). Describes the link target.
      "encType": "application/json",  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The media type in which to submit the request data.
      "schema": {
        "additionalItems": null,  // object, optional, Any additional items.
        "dependencies": null,  // object, optional, The dependencies.
        "items": null,  // object, optional, An item.
        "definitions": null,  // object, optional, Definitions.
        "patternProperties": null,  // object, optional, The pattern properties.
        "properties": null,  // object, optional, The properties.
        "allOf": [  // array of object, optional
          null
        ],
        "anyOf": [  // array of object, optional
          null
        ],
        "oneOf": [  // array of object, optional
          null
        ],
        "not": null,  // object, optional, Not.
        "links": [  // array of object, optional
          null
        ],
        "fragmentResolution": "string",  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The fragment resolution.
        "media": {
          "type": "string",  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The media type. See [Multipurpose Internet Mail Extensions (MIME) Part Two: Media Types](https://tools.ietf.org/html/rfc2046).
          "binaryEncoding": "string"  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The content-encoding scheme. See [Multipurpose Internet Mail Extensions (MIME) Part One: Format of Internet Message Bodies](https://tools.ietf.org/html/rfc2045).
        },
        "pathStart": "string"  // string, format: uri, optional, minLength: 0, maxLength: 2147483647, To apply this schema to the instances' URIs, start the URIs with this value.
      },
      "targetSchema": {
        "additionalItems": null,  // object, optional, Any additional items.
        "dependencies": null,  // object, optional, The dependencies.
        "items": null,  // object, optional, An item.
        "definitions": null,  // object, optional, Definitions.
        "patternProperties": null,  // object, optional, The pattern properties.
        "properties": null,  // object, optional, The properties.
        "allOf": [  // array of object, optional
          null
        ],
        "anyOf": [  // array of object, optional
          null
        ],
        "oneOf": [  // array of object, optional
          null
        ],
        "not": null,  // object, optional, Not.
        "links": [  // array of object, optional
          null
        ],
        "fragmentResolution": "string",  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The fragment resolution.
        "media": {
          "type": "string",  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The media type. See [Multipurpose Internet Mail Extensions (MIME) Part Two: Media Types](https://tools.ietf.org/html/rfc2046).
          "binaryEncoding": "string"  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The content-encoding scheme. See [Multipurpose Internet Mail Extensions (MIME) Part One: Format of Internet Message Bodies](https://tools.ietf.org/html/rfc2045).
        },
        "pathStart": "string"  // string, format: uri, optional, minLength: 0, maxLength: 2147483647, To apply this schema to the instances' URIs, start the URIs with this value.
      }
    }
  ]
}
```

## Response 500

**Response Content-Type:** `application/json`

Internal Server Error.

See [error](../../schemas/error.md)

## Response default

**Response Content-Type:** `application/json`

Default response.

See [error](../../schemas/error.md)
