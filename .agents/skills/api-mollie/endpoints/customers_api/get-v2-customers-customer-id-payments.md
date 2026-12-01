# GET /v2/customers/{customerId}/payments

## Extensions

| Extension | Value |
| --- | --- |
| `speakeasy-name-override` | `list-payments` |
| `speakeasy-group` | `customers` |

| | |
| --- | --- |
| **Method** | `GET` |
| **URL** | `/v2/customers/{customerId}/payments` |
| **Full URL** | `https://api.mollie.com/v2/customers/{customerId}/payments` |
| **Auth** | apiKey; advancedAccessToken (scopes: customers.read, payments.read); oAuth (scopes: customers.read, payments.read) |

## Input

### Query Parameters

| Parameter | Type | Required | Description |
| --- | --- | --- | --- |
| `from` | string | No | Provide an ID to start the result set from the item with the given ID and onwards. This allows you to paginate the result set. |
| `limit` | array[integer, null] (1..250) | No | The maximum number of items to return. Defaults to 50 items. |
| `sort` | string (`asc`, `desc`) | No | Used for setting the direction of the result set. Defaults to descending order, meaning the results are ordered from newest to oldest. |
| `profileId` | string | No | The identifier referring to the [profile](get-profile) you wish to retrieve the resources for.  Most API credentials are linked to a single profile. In these cases the `profileId` must not be sent. For organization-level credentials such as OAuth access tokens however, the `profileId` parameter is required. |
| `testmode` | boolean | No | Most API credentials are specifically created for either live mode or test mode. In those cases the `testmode` query parameter must not be sent. For organization-level credentials such as OAuth access tokens, you can enable test mode by setting the `testmode` query parameter to `true`.  Test entities cannot be retrieved when the endpoint is set to live mode, and vice versa. |

## Response 200

**Response Content-Type:** `application/hal+json`

A list of payment objects.

```jsonc
{
  "count": 5,  // integer, required, min: 0, max: 250, The number of items in this result set. If more items are available, a `_links.next` URL will be present in the result as well.  The maximum number of items per result set is controlled by the `limit` property provided in the request. The default limit is 50 items.
  "_embedded": {
    "payments": [  // array of list-payment-response, optional
      {
        "resource": "payment",  // string, required, Indicates the response contains a payment object. Will always contain the string `payment` for this endpoint.
        "id": "string",  // string, required, The identifier uniquely referring to this payment. Mollie assigns this identifier at payment creation time. Mollie will always refer to the payment by this ID. Example: `tr_5B8cwPMGnU6qLbRvo7qEZo`.
        "mode": "live",  // string, required, enum: "live", "test", Whether this entity was created in live mode or in test mode.
        "description": "Chess Board",  // string, required, maxLength: 255, The description of the payment will be shown to your customer on their card or bank statement when possible. We truncate the description automatically according to the limits of the used payment method. The description is also visible in any exports you generate.  We recommend you use a unique identifier so that you can always link the payment to the order in your back office. This is particularly useful for bookkeeping.  The maximum length of the description field differs per payment method, with the absolute maximum being 255 characters. The API will not reject strings longer than the maximum length but it will truncate them to fit.
        "amount": {
          "currency": "EUR",  // string, required, A three-character ISO 4217 currency code.
          "value": "10.00"  // string, required, A string containing an exact monetary amount in the given currency.
        },
        "amountRefunded": {
          "currency": "EUR",  // string, required, A three-character ISO 4217 currency code.
          "value": "10.00"  // string, required, A string containing an exact monetary amount in the given currency.
        },
        "amountRemaining": {
          "currency": "EUR",  // string, required, A three-character ISO 4217 currency code.
          "value": "10.00"  // string, required, A string containing an exact monetary amount in the given currency.
        },
        "amountCaptured": {
          "currency": "EUR",  // string, required, A three-character ISO 4217 currency code.
          "value": "10.00"  // string, required, A string containing an exact monetary amount in the given currency.
        },
        "amountChargedBack": {
          "currency": "EUR",  // string, required, A three-character ISO 4217 currency code.
          "value": "10.00"  // string, required, A string containing an exact monetary amount in the given currency.
        },
        "redirectUrl": "https://example.org/redirect",  // array[string, null], optional, The URL your customer will be redirected to after the payment process.  It could make sense for the redirectUrl to contain a unique identifier – like your order ID – so you can show the right page referencing the order when your customer returns.  The parameter is normally required, but can be omitted for recurring payments (`sequenceType: recurring`) and for Apple Pay payments with an `applePayPaymentToken`.
        "cancelUrl": "https://example.org/cancel",  // array[string, null], optional, The URL your customer will be redirected to when the customer explicitly cancels the payment. If this URL is not provided, the customer will be redirected to the `redirectUrl` instead — see above.  Mollie will always give you status updates via webhooks, including for the canceled status. This parameter is therefore entirely optional, but can be useful when implementing a dedicated customer-facing flow to handle payment cancellations.
        "webhookUrl": "https://example.org/webhooks",  // array[string, null], optional, The webhook URL where we will send payment status updates to.  The webhookUrl is optional, but without a webhook you will miss out on important status changes to your payment.  The webhookUrl must be reachable from Mollie's point of view, so you cannot use `localhost`. If you want to use webhook during development on `localhost`, you must use a tool like ngrok to have the webhooks delivered to your local machine.
        "lines": [  // array of object, optional
          {
            "type": "physical",  // string, optional, enum: "physical", "digital", "shipping_fee", "discount", "store_credit", "gift_card", "surcharge", "tip", The type of product purchased. For example, a physical or a digital product.  The `tip` payment line type is not available when creating a payment.
            "description": "LEGO 4440 Forest Police Station",  // string, required, A description of the line item. For example *LEGO 4440 Forest Police Station*.
            "quantity": 1,  // integer, required, min: 1, The number of items.
            "quantityUnit": "pcs",  // string, optional, The unit for the quantity. For example *pcs*, *kg*, or *cm*.
            "unitPrice": {
              "currency": "EUR",  // string, required, A three-character ISO 4217 currency code.
              "value": "10.00"  // string, required, A string containing an exact monetary amount in the given currency.
            },
            "discountAmount": {
              "currency": "EUR",  // string, required, A three-character ISO 4217 currency code.
              "value": "10.00"  // string, required, A string containing an exact monetary amount in the given currency.
            },
            "totalAmount": {
              "currency": "EUR",  // string, required, A three-character ISO 4217 currency code.
              "value": "10.00"  // string, required, A string containing an exact monetary amount in the given currency.
            },
            "vatRate": "21.00",  // string, optional, The VAT rate applied to the line, for example `21.00` for 21%. The vatRate should be passed as a string and not as a float, to ensure the correct number of decimals are passed.
            "vatAmount": {
              "currency": "EUR",  // string, required, A three-character ISO 4217 currency code.
              "value": "10.00"  // string, required, A string containing an exact monetary amount in the given currency.
            },
            "sku": "9780241661628",  // string, optional, maxLength: 64, The SKU, EAN, ISBN or UPC of the product sold.
            "categories": [  // array of line-categories-response, optional
              "eco"
            ],
            "imageUrl": "https://...",  // string, optional, A link pointing to an image of the product sold.
            "productUrl": "https://...",  // string, optional, A link pointing to the product page in your web shop of the product sold.
            "recurring": {
              "description": "Gym subscription",  // string, optional, A description of the recurring item. If not present, the main description of the item will be used.
              "interval": "12 months",  // string, required, pattern: "^(\d+) (days?|weeks?|months?)$", Cadence unit of the recurring item. For example: `12 months`, `52 weeks` or `365 days`.  Possible values: `... days`, `... weeks`, `... months`.
              "amount": {
                "currency": "EUR",  // string, required, A three-character ISO 4217 currency code.
                "value": "10.00"  // string, required, A string containing an exact monetary amount in the given currency.
              },
              "times": 1,  // integer, optional, Total number of charges for the subscription to complete. Leave empty for ongoing subscription.
              "startDate": "2024-12-12"  // array[string, null], optional, The start date of the subscription if it does not start right away (format `YYYY-MM-DD`)
            }
          }
        ],
        "billingAddress": {
          "title": "Mr.",  // string, optional, The title of the person, for example *Mr.* or *Mrs.*.
          "givenName": "Piet",  // string, optional, The given name (first name) of the person should be at least two characters and cannot contain only numbers.  Required for payment methods `alma`, `billie`, `in3`, `klarna` and `riverty`.
          "familyName": "Mondriaan",  // string, optional, The given family name (surname) of the person should be at least two characters and cannot contain only numbers.  Required for payment methods `alma`, `billie`, `in3`, `klarna` and `riverty`.
          "organizationName": "Mollie B.V.",  // string, optional, The name of the organization, in case the addressee is an organization.
          "streetAndNumber": "Keizersgracht 126",  // string, optional, A street and street number.  Required for payment methods `alma`, `billie`, `in3`, `klarna` and `riverty`.
          "streetAdditional": "Apt. 1",  // string, optional, Any additional addressing details, for example an apartment number.
          "postalCode": "1234AB",  // string, optional, A postal code. This field may be required if the provided country has a postal code system.  Required for payment methods `alma`, `billie`, `in3`, `klarna` and `riverty`.
          "email": "piet@example.org",  // string, optional, A valid e-mail address.  If you provide the email address for a `banktransfer` payment, we will automatically send the instructions email upon payment creation. The language of the email will follow the locale parameter of the payment.  Required for payment methods `alma`, `billie`, `in3`, `klarna` and `riverty`.  If the domain contains non-ASCII characters, encode it as Punycode per [RFC 3492](https://www.rfc-editor.org/rfc/rfc3492).
          "phone": 31208202070,  // string, optional, If provided, it must be in the [E.164](https://en.wikipedia.org/wiki/E.164) format. For example: +31208202070.
          "city": "Amsterdam",  // string, optional, A city name.  Required for payment methods `alma`, `billie`, `in3`, `klarna` and `riverty`.
          "region": "Noord-Holland",  // string, optional, The top-level administrative subdivision of the country. For example: Noord-Holland.
          "country": "NL"  // string, optional, A country code in [ISO 3166-1 alpha-2](https://en.wikipedia.org/wiki/ISO_3166-1_alpha-2) format.  Required for payment methods `alma`, `billie`, `in3`, `klarna` and `riverty`.
        },
        "shippingAddress": {
          "title": "Mr.",  // string, optional, The title of the person, for example *Mr.* or *Mrs.*.
          "givenName": "Piet",  // string, optional, The given name (first name) of the person should be at least two characters and cannot contain only numbers.  Required for payment methods `alma`, `billie`, `in3`, `klarna` and `riverty`.
          "familyName": "Mondriaan",  // string, optional, The given family name (surname) of the person should be at least two characters and cannot contain only numbers.  Required for payment methods `alma`, `billie`, `in3`, `klarna` and `riverty`.
          "organizationName": "Mollie B.V.",  // string, optional, The name of the organization, in case the addressee is an organization.
          "streetAndNumber": "Keizersgracht 126",  // string, optional, A street and street number.  Required for payment methods `alma`, `billie`, `in3`, `klarna` and `riverty`.
          "streetAdditional": "Apt. 1",  // string, optional, Any additional addressing details, for example an apartment number.
          "postalCode": "1234AB",  // string, optional, A postal code. This field may be required if the provided country has a postal code system.  Required for payment methods `alma`, `billie`, `in3`, `klarna` and `riverty`.
          "email": "piet@example.org",  // string, optional, A valid e-mail address.  If you provide the email address for a `banktransfer` payment, we will automatically send the instructions email upon payment creation. The language of the email will follow the locale parameter of the payment.  Required for payment methods `alma`, `billie`, `in3`, `klarna` and `riverty`.  If the domain contains non-ASCII characters, encode it as Punycode per [RFC 3492](https://www.rfc-editor.org/rfc/rfc3492).
          "phone": 31208202070,  // string, optional, If provided, it must be in the [E.164](https://en.wikipedia.org/wiki/E.164) format. For example: +31208202070.
          "city": "Amsterdam",  // string, optional, A city name.  Required for payment methods `alma`, `billie`, `in3`, `klarna` and `riverty`.
          "region": "Noord-Holland",  // string, optional, The top-level administrative subdivision of the country. For example: Noord-Holland.
          "country": "NL"  // string, optional, A country code in [ISO 3166-1 alpha-2](https://en.wikipedia.org/wiki/ISO_3166-1_alpha-2) format.  Required for payment methods `alma`, `billie`, `in3`, `klarna` and `riverty`.
        },
        "locale": "en_US",  // array[string, null], optional, enum: "ca_ES", "cs_CZ", "da_DK", "de_AT", "de_CH", "de_DE", "de_LU", "el_GR", "en_BE", "en_GB", "en_NL", "en_US", "es_ES", "fi_FI", "fr_BE", "fr_FR", "fr_LU", "hu_HU", "is_IS", "it_IT", "lt_LT", "lv_LV", "nb_NO", "nl_BE", "nl_NL", "pl_PL", "pt_PT", "sk_SK", "sl_SI", "sv_SE", "tr_TR", null, Sets the language for customer-facing content and communications.
        "countryCode": "BE",  // array[string, null], optional, minLength: 2, maxLength: 2, This optional field contains your customer's ISO 3166-1 alpha-2 country code, detected by us during checkout. This field is omitted if the country code was not detected.
        "method": null,  // any, optional
        "issuer": "ideal_INGBNL2A",  // array[string, null], optional, \**Only relevant for iDEAL, KBC/CBC, gift card, and voucher payments.**  \**⚠️ With the introduction of iDEAL 2 in 2025, this field will be ignored for iDEAL payments. For more information on the migration, refer to our [help center](https://help.mollie.com/hc/articles/19100313768338-iDEAL-2-0).**  Some payment methods are a network of connected banks or card issuers. In these cases, after selecting the payment method, the customer may still need to select the appropriate issuer before the payment can proceed.  We provide hosted issuer selection screens, but these screens can be skipped by providing the `issuer` via the API up front.  The full list of issuers for a specific method can be retrieved via the Methods API by using the optional `issuers` include.  A valid issuer for iDEAL is for example `ideal_INGBNL2A` (for ING Bank).
        "restrictPaymentMethodsToCountry": "NL",  // array[string, null], optional, For digital goods in most jurisdictions, you must apply the VAT rate from your customer's country. Choose the VAT rates you have used for the order to ensure your customer's country matches the VAT country.  Use this parameter to restrict the payment methods available to your customer to those from a single country.  If available, the credit card method will still be offered, but only cards from the allowed country are accepted.  The field expects a country code in ISO 3166-1 alpha-2 format, for example `NL`.
        "metadata": null,  // any, optional, Provide any data you like, for example a string or a JSON object. We will save the data alongside the entity. Whenever you fetch the entity with our API, we will also include the metadata. You can use up to approximately 1kB.
        "captureMode": "manual",  // array[string, null], optional, enum: "automatic", "manual", Indicate if the funds should be captured immediately or if you want to [place a hold](https://docs.mollie.com/docs/place-a-hold-for-a-payment#/)  and capture at a later time.  This field needs to be set to `manual` for method `riverty`.
        "captureDelay": "8 hours",  // array[string, null], optional, pattern: "^\d+ (hours?|days?)$", \**Only relevant if you wish to manage authorization and capturing separately.**  Some payment methods allow placing a hold on the card or bank account. This hold or 'authorization' can then at a later point either be 'captured' or canceled.  By default, we charge the customer's card or bank account immediately when they complete the payment. If you set a capture delay however, we will delay the automatic capturing of the payment for the specified amount of time. For example `8 hours` or `2 days`.  To schedule an automatic capture, the `captureMode` must be set to `automatic`.  The maximum delay is 7 days (168 hours).  Possible values: `... hours` `... days`
        "captureBefore": "2024-03-20T09:28:37+00:00",  // array[string, null], optional, Indicates the date before which the payment needs to be captured, in ISO 8601 format. From this date onwards we can no longer guarantee a successful capture. The parameter is omitted if the payment is not authorized (yet).
        "applicationFee": {
          "amount": {
            "currency": "EUR",  // string, required, A three-character ISO 4217 currency code.
            "value": "10.00"  // string, required, A string containing an exact monetary amount in the given currency.
          },
          "description": "Platform fee"  // string, required, maxLength: 255, The description of the application fee. This will appear on settlement reports towards both you and the connected merchant.
        },
        "routing": [  // array of entity-payment-route-response, optional
          {
            "resource": "route",  // string, required, Indicates the response contains a route object. Will always contain the string `route` for this endpoint.
            "id": "string",  // string, required, The identifier uniquely referring to this route. Mollie will always refer to the route by this ID. Example: `rt_5B8cwPMGnU6qLbRvo7qEZo`.
            "mode": "live",  // string, required, enum: "live", "test", Whether this entity was created in live mode or in test mode.
            "amount": {
              "currency": "EUR",  // string, required, A three-character ISO 4217 currency code.
              "value": "10.00"  // string, required, A string containing an exact monetary amount in the given currency.
            },
            "destination": {
              "type": "organization",  // string, required, enum: "organization", The type of destination. Currently only the destination type `organization` is supported.
              "organizationId": "org_1234567"  // string, required, pattern: "^org_.+$"
            },
            "createdAt": "2024-12-12T10:00:00+00:00",  // string, required, The date and time when the route was created. The date is given in ISO 8601 format.
            "releaseDate": "2024-12-12",  // array[string, null], optional, Optionally, schedule this portion of the payment to be transferred to its destination on a later date. The date must be given in `YYYY-MM-DD` format.  If no date is given, the funds become available to the connected merchant as soon as the payment succeeds.
            "_links": {
              "self": {
                "href": "https://...",  // string, required, The actual URL string.
                "type": "application/hal+json"  // string, required, The content type of the page or endpoint the URL points to.
              },
              "payment": {
                "href": "https://...",  // string, required, The actual URL string.
                "type": "application/hal+json"  // string, required, The content type of the page or endpoint the URL points to.
              }
            }
          }
        ],
        "sequenceType": "oneoff",  // string, required, enum: "oneoff", "first", "recurring"
        "subscriptionId": "string",  // array[string, null], optional, If the payment was automatically created via a subscription, the ID of the [subscription](get-subscription) will be added to the response.
        "mandateId": "string",  // array[string, null], optional, \**Only relevant for recurring payments and stored cards.**  When creating recurring or stored cards payments, the ID of a specific [mandate](get-mandate) can be supplied to indicate which of the customer's accounts should be debited.
        "customerId": "cst_5B8cwPMGnU",  // string, optional, pattern: "^cst_.+$"
        "profileId": "pfl_5B8cwPMGnU",  // string, required, pattern: "^pfl_.+$", The identifier referring to the [profile](get-profile) this entity belongs to.  Most API credentials are linked to a single profile. In these cases the `profileId` can be omitted in the creation request. For organization-level credentials such as OAuth access tokens however, the `profileId` parameter is required.
        "settlementId": "string",  // array[string, null], optional, The identifier referring to the [settlement](get-settlement) this payment was settled with.
        "orderId": "string",  // array[string, null], optional, If the payment was created for an [order](get-order), the ID of that order will be part of the response.
        "status": "string",  // string, required
        "statusReason": {
          "code": "string",  // string, required
          "message": "The account associated with the card has insufficient funds. The shopper should use another payment method or\ncontact their bank."  // string, required, A description of the status reason, localized according to the payment `locale`.
        },
        "isCancelable": true,  // array[boolean, null], optional, Whether the payment can be canceled. This parameter is omitted if the payment reaches a final state.
        "details": {
          "consumerName": "John Doe",  // array[string, null], optional, The customer's name, if made available by the payment method. For card payments, refer to `details.cardHolder`.
          "consumerAccount": "NL91ABNA0417164300",  // array[string, null], optional, The customer's account reference.  For banking-based payment methods — such as iDEAL — this is normally either an IBAN or a domestic bank account number.  For PayPal, the account reference is an email address.  For card and Bancontact payments, refer to `details.cardNumber`.
          "consumerBic": "ABNANL2A",  // array[string, null], optional, The BIC of the customer's bank account, if applicable.
          "shippingAddress": null,  // array[object, null], optional, For wallet payment methods — such as Apple Pay and PayPal — the shipping address is often already known by the wallet provider. In these cases the shipping address may be available as a payment detail.
          "cardNumber": "************1234",  // array[string, null], optional, The customer's masked card number.
          "bankName": "Mollie Bank",  // string, optional, The name of the bank that the customer will need to make the bank transfer payment towards.
          "bankAccount": "NL91ABNA0417164300",  // string, optional, The bank account number the customer will need to make the bank transfer payment towards.
          "bankBic": "ABNANL2A",  // string, optional, The BIC of the bank the customer will need to make the bank transfer payment towards.
          "transferReference": "...",  // array[string, null], optional, The Mollie-generated reference the customer needs to use when transfering the amount. Do not apply any formatting here; show it to the customer as-is.
          "bizumReference": "2901tq2ure1d",  // array[string, null], optional, Bizum payment reference of the transaction.
          "cardFingerprint": "...",  // array[string, null], optional, A unique fingerprint for this specific card. Can be used to identify returning customers.
          "cardHolder": "John Doe",  // array[string, null], optional, The customer's name as shown on their card.
          "cardAudience": "consumer",  // array[string, null], optional, enum: "consumer", "business", The card's target audience, if known.
          "cardLabel": "Mastercard",  // array[string, null], optional, enum: "American Express", "Carta Si", "Carte Bleue", "Cartes Bancaires", "Dankort", "Diners Club", "Discover", "JCB", "Laser", "Maestro", "Mastercard", "Unionpay", "Visa", "Vpay", null, The card's label, if known.
          "cardCountryCode": "NL",  // array[string, null], optional, The ISO 3166-1 alpha-2 country code of the country the card was issued in.
          "cardExpiryDate": "12/25",  // array[string, null], optional, The expiry date (`MM/YY`) of the card as displayed on the card.
          "cardFunding": "credit",  // array[string, null], optional, enum: "debit", "credit", "prepaid", "deferred-debit", The card type.
          "cardSecurity": "normal",  // array[string, null], optional, enum: "normal", "3dsecure", The level of security applied during card processing.
          "feeRegion": "maestro",  // array[string, null], optional, enum: "american-express", "amex-intra-eea", "carte-bancaire", "cartes-bancaires-business", "cartes-bancaires-consumer", "domestic", "inter", "intra-eu", "intra-eu-corporate", "intra_eea", "maestro", "mastercard-credit-business-domestic", "mastercard-credit-consumer-domestic", "mastercard-credit-consumer-intra-eea", "mastercard-debit-business-domestic", "mastercard-debit-business-intra-eea", "mastercard-debit-consumer-domestic", "mastercard-debit-consumer-inter", "mastercard-debit-consumer-intra-eea", "other", "visa-credit-business-domestic", "visa-credit-consumer-domestic", "visa-credit-consumer-inter", "visa-credit-consumer-intra-eea", "visa-debit-business-domestic", "visa-debit-business-intra-eea", "visa-debit-consumer-domestic", "visa-debit-consumer-inter", "visa-debit-consumer-intra-eea", The applicable card fee region.
          "cardMaskedNumber": "...",  // array[string, null], optional, The first6 and last4 digits of the card number.
          "card3dsEci": "...",  // array[string, null], optional, The outcome of authentication attempted on transactions enforced by 3DS (ie valid only for `oneoff` and `first`).
          "cardBin": "...",  // array[string, null], optional, The first6 digit of the card bank identification number.
          "cardIssuer": "...",  // array[string, null], optional, The issuer of the Card.
          "failureReason": "card_declined",  // array[string, null], optional, enum: "authentication_abandoned", "authentication_failed", "authentication_required", "authentication_unavailable_acs", "card_declined", "card_expired", "inactive_card", "insufficient_funds", "invalid_cvv", "invalid_card_holder_name", "invalid_card_number", "invalid_card_type", "possible_fraud", "refused_by_issuer", "unknown_reason", A failure code to help understand why the payment failed.
          "failureMessage": "Your card was declined.",  // array[string, null], optional, A human-friendly failure message that can be shown to the customer. The message is translated in accordance with the payment's locale setting.
          "wallet": "applepay",  // array[string, null], optional, enum: "applepay", "googlepay", The wallet used when creating the payment.
          "multibancoReference": 123456789,  // array[string, null], optional, Multibanco payment reference of the transaction.
          "multibancoEntity": 98765,  // array[string, null], optional, Multibanco entity reference of the transaction.
          "paypalReference": "...",  // array[string, null], optional, PayPal's reference for the payment.
          "paypalPayerId": "...",  // array[string, null], optional, ID of the customer's PayPal account.
          "sellerProtection": "ELIGIBLE",  // array[string, null], optional, enum: "ELIGIBLE", "PARTIALLY_ELIGIBLE", "NOT_ELIGIBLE", "Eligible", "Ineligible", "Partially Eligible - INR Only", "Partially Eligible - Unauth Only", "Partially Eligible", "None", "Active", "Fraud Control - Unauth Premium Eligible", Indicates to what extent the payment is eligible for PayPal's Seller Protection. Only available for PayPal payments, and if the information is made available by PayPal.
          "paypalFee": {
            "currency": "EUR",  // string, required, A three-character ISO 4217 currency code.
            "value": "10.00"  // string, required, A string containing an exact monetary amount in the given currency.
          },
          "customerReference": "...",  // string, optional, The paysafecard customer reference either provided via the API or otherwise auto-generated by Mollie.
          "terminalId": "term_12345",  // string, optional, The ID of the terminal device where the payment took place on.
          "maskedNumber": "...",  // array[string, null], optional, The first 6 digits & last 4 digits of the customer's masked card number.
          "creditorIdentifier": "...",  // array[string, null], optional, The creditor identifier indicates who is authorized to execute the payment. In this case, it is a reference to Mollie.
          "dueDate": "2025-01-01",  // array[string, null], format: date, optional, Estimated date the payment is debited from the customer's bank account, in `YYYY-MM-DD` format.
          "signatureDate": "2024-03-20",  // array[string, null], format: date, optional, Date the payment has been signed by the customer, in `YYYY-MM-DD` format. Only available if the payment has been signed.
          "bankReasonCode": "...",  // array[string, null], optional, The official reason why this payment has failed. A detailed description of each reason is available on the website of the European Payments Council.
          "bankReason": "...",  // array[string, null], optional, A human-friendly description of the failure reason.
          "endToEndIdentifier": "...",  // array[string, null], optional, The end-to-end identifier you provided in the batch file.
          "mandateReference": "...",  // array[string, null], optional, The mandate reference you provided in the batch file.
          "batchReference": "...",  // array[string, null], optional, The batch reference you provided in the batch file.
          "fileReference": "...",  // array[string, null], optional, The file reference you provided in the batch file.
          "qrCode": {
            "height": 300,  // integer, optional, The height of the QR code image in pixels.
            "width": 300,  // integer, optional, The width of the QR code image in pixels.
            "src": "https://www.mollie.com/images/qr-code.png"  // string, optional, The URL to the QR code image.
          },
          "voucherNumber": "...",  // string, optional, For payments with gift cards: the masked gift card number of the first gift card applied to the payment.
          "giftcards": [  // array of object, optional
            null
          ],
          "issuer": "...",  // string, optional, For payments with vouchers: the brand name of the first voucher applied.
          "vouchers": [  // array of object, optional
            null
          ],
          "remainderAmount": {
            "currency": "EUR",  // string, required, A three-character ISO 4217 currency code.
            "value": "10.00"  // string, required, A string containing an exact monetary amount in the given currency.
          },
          "remainderMethod": "creditcard",  // string, optional, The payment method used to pay the remainder amount, after all gift cards or vouchers were applied.
          "remainderDetails": null  // object, optional, \**Optional include.** The full payment method details of the remainder payment.
        },
        "createdAt": "2024-03-20T09:13:37+00:00",  // string, required, The entity's date and time of creation, in [ISO 8601](https://en.wikipedia.org/wiki/ISO_8601) format.
        "authorizedAt": "2024-03-20T09:28:37+00:00",  // array[string, null], optional, The date and time the payment became authorized, in ISO 8601 format. This parameter is omitted if the payment is not authorized (yet).
        "paidAt": "2024-03-20T09:28:37+00:00",  // array[string, null], optional, The date and time the payment became paid, in ISO 8601 format. This parameter is omitted if the payment is not completed (yet).
        "canceledAt": "2024-03-20T09:28:37+00:00",  // array[string, null], optional, The date and time the payment was canceled, in ISO 8601 format. This parameter is omitted if the payment is not canceled (yet).
        "expiresAt": "2024-03-20T09:28:37+00:00",  // array[string, null], optional, The date and time the payment will expire, in ISO 8601 format. This parameter is omitted if the payment can no longer expire.
        "expiredAt": "2024-03-20T09:28:37+00:00",  // array[string, null], optional, The date and time the payment was expired, in ISO 8601 format. This parameter is omitted if the payment did not expire (yet).
        "failedAt": "2024-03-20T09:28:37+00:00",  // array[string, null], optional, The date and time the payment failed, in ISO 8601 format. This parameter is omitted if the payment did not fail (yet).
        "dueDate": "2025-01-01",  // array[string, null], optional, The date by which the payment should be completed in `YYYY-MM-DD` format. Sending `null` has the same effect as omitting the field.
        "storeCredentials": true,  // array[boolean], optional, Whether the card details should be stored for the customer after a successful payment. This will create a mandate for the customer,  allowing for future customer present saved-card CIT payments. Requires customerId, cardToken, and the creditcard method to be specified.
        "testmode": false,  // array[boolean, null], optional, Whether to create the entity in test mode or live mode.  Most API credentials are specifically created for either live mode or test mode, in which case this parameter must not be sent. For organization-level credentials such as OAuth access tokens, you can enable test mode by setting `testmode` to `true`.
        "_links": {
          "self": {
            "href": "https://...",  // string, required, The actual URL string.
            "type": "application/hal+json"  // string, required, The content type of the page or endpoint the URL points to.
          },
          "checkout": {
            "href": "https://...",  // string, required, The actual URL string.
            "type": "application/hal+json"  // string, required, The content type of the page or endpoint the URL points to.
          },
          "mobileAppCheckout": {
            "href": "https://...",  // string, required, The actual URL string.
            "type": "application/hal+json"  // string, required, The content type of the page or endpoint the URL points to.
          },
          "changePaymentState": {
            "href": "https://...",  // string, optional, The actual URL string.
            "type": "application/hal+json"  // string, optional, The content type of the page or endpoint the URL points to.
          },
          "dashboard": {
            "href": "https://...",  // string, required, The actual URL string.
            "type": "application/hal+json"  // string, required, The content type of the page or endpoint the URL points to.
          },
          "refunds": {
            "href": "https://...",  // string, required, The actual URL string.
            "type": "application/hal+json"  // string, required, The content type of the page or endpoint the URL points to.
          },
          "chargebacks": {
            "href": "https://...",  // string, required, The actual URL string.
            "type": "application/hal+json"  // string, required, The content type of the page or endpoint the URL points to.
          },
          "captures": {
            "href": "https://...",  // string, required, The actual URL string.
            "type": "application/hal+json"  // string, required, The content type of the page or endpoint the URL points to.
          },
          "settlement": {
            "href": "https://...",  // string, required, The actual URL string.
            "type": "application/hal+json"  // string, required, The content type of the page or endpoint the URL points to.
          },
          "customer": {
            "href": "https://...",  // string, required, The actual URL string.
            "type": "application/hal+json"  // string, required, The content type of the page or endpoint the URL points to.
          },
          "mandate": {
            "href": "https://...",  // string, required, The actual URL string.
            "type": "application/hal+json"  // string, required, The content type of the page or endpoint the URL points to.
          },
          "subscription": {
            "href": "https://...",  // string, required, The actual URL string.
            "type": "application/hal+json"  // string, required, The content type of the page or endpoint the URL points to.
          },
          "order": {
            "href": "https://...",  // string, required, The actual URL string.
            "type": "application/hal+json"  // string, required, The content type of the page or endpoint the URL points to.
          },
          "terminal": {
            "href": "https://...",  // string, required, The actual URL string.
            "type": "application/hal+json"  // string, required, The content type of the page or endpoint the URL points to.
          },
          "status": {
            "href": "https://...",  // string, required, The actual URL string.
            "type": "application/hal+json"  // string, required, The content type of the page or endpoint the URL points to.
          },
          "payOnline": {
            "href": "https://...",  // string, required, The actual URL string.
            "type": "application/hal+json"  // string, required, The content type of the page or endpoint the URL points to.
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

## Response 429

**Response Content-Type:** `application/hal+json`

Rate Limit has been reached.

See [error-response](../../schemas/error-response.md)
