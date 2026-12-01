# POST /storedPaymentMethods

## Extensions

| Extension | Value |
| --- | --- |
| `sortIndex` | `1` |
| `methodName` | `storedPaymentMethods` |

| | |
| --- | --- |
| **Method** | `POST` |
| **URL** | `/storedPaymentMethods` |
| **Full URL** | `https://checkout-test.adyen.com/v72/storedPaymentMethods` |
| **Auth** | BasicAuth; ApiKeyAuth |
| **Request Content-Type** | `application/json` |

## Input

### Payload

```jsonc
{
  "merchantAccount": "string",  // string, required, The merchant account identifier, with which you want to process the transaction.
  "opi": {
    "includeIssuerId": false,  // boolean, optional, When set to true, includes the OPI issuer ID in the response.
    "includeTransToken": false  // boolean, optional, When set to true, includes an OPI transaction token in the response when the payment creates a stored payment method.
  },
  "paymentMethod": {
    "brand": "string",  // string, optional, Secondary brand of the card. For example: **plastix**, **hmclub**.
    "cvc": "string",  // string, optional, The card verification code. Only collect raw card data if you are [fully PCI compliant](https://docs.adyen.com/development-resources/pci-dss-compliance-guide).
    "encryptedCard": "string",  // string, optional, maxLength: 40000, The encrypted card.
    "encryptedCardNumber": "string",  // string, optional, maxLength: 15000, The encrypted card number.
    "encryptedExpiryMonth": "string",  // string, optional, maxLength: 15000, The encrypted card expiry month.
    "encryptedExpiryYear": "string",  // string, optional, maxLength: 15000, The encrypted card expiry year.
    "encryptedSecurityCode": "string",  // string, optional, maxLength: 15000, The encrypted card verification code.
    "expiryMonth": "string",  // string, optional, The card expiry month. Only collect raw card data if you are [fully PCI compliant](https://docs.adyen.com/development-resources/pci-dss-compliance-guide).
    "expiryYear": "string",  // string, optional, The card expiry year. Only collect raw card data if you are [fully PCI compliant](https://docs.adyen.com/development-resources/pci-dss-compliance-guide).
    "holderName": "string",  // string, optional, The name of the card holder.
    "number": "string",  // string, optional, The card number. Only collect raw card data if you are [fully PCI compliant](https://docs.adyen.com/development-resources/pci-dss-compliance-guide).
    "type": "string"  // string, optional, Set to **scheme**.
  },
  "recurringProcessingModel": "CardOnFile",  // string, required, enum: "CardOnFile", "Subscription", "UnscheduledCardOnFile", Defines a recurring payment type. Required when creating a token to store payment details. Allowed values: \* `Subscription` – A transaction for a fixed or variable amount, which follows a fixed schedule. \* `CardOnFile` – With a card-on-file (CoF) transaction, card details are stored to enable one-click or omnichannel journeys, or simply to streamline the checkout process. Any subscription not following a fixed schedule is also considered a card-on-file transaction. \* `UnscheduledCardOnFile` – An unscheduled card-on-file (UCoF) transaction is a transaction that occurs on a non-fixed schedule and/or have variable amounts. For example, automatic top-ups when a cardholder's balance drops below a certain amount.
  "shopperEmail": "string",  // string, optional, The shopper's email address. We recommend that you provide this data, as it is used in velocity fraud checks.
  "shopperIP": "string",  // string, optional, The IP address of a shopper.
  "shopperReference": "string"  // string, required, A unique identifier for the shopper (for example, user ID or account ID).
}
```

## Response 201

**Response Content-Type:** `application/json`

Created - the request has been fulfilled and has resulted in one or more new
resources being created.

### Response Headers (201)

| Header | Type | Description |
| --- | --- | --- |
| `Idempotency-Key` | string | The idempotency key used for processing the request. Present if the key was provided in the request. |

```jsonc
{
  "alias": "string",  // string, optional, The alias of the credit card number.  Applies only to recurring contracts storing credit card details
  "aliasType": "string",  // string, optional, The alias type of the credit card number.  Applies only to recurring contracts storing credit card details.
  "billingAddress": {
    "city": "string",  // string, required, maxLength: 3000, The name of the city. Maximum length: 3000 characters.
    "country": "string",  // string, required, The two-character ISO-3166-1 alpha-2 country code. For example, **US**. \> If you don't know the country or are not collecting the country from the shopper, provide `country` as `ZZ`.
    "houseNumberOrName": "string",  // string, required, maxLength: 3000, The number or name of the house. Maximum length: 3000 characters.
    "postalCode": "string",  // string, required, A maximum of five digits for an address in the US, or a maximum of ten characters for an address in all other countries.
    "stateOrProvince": "string",  // string, optional, The two-character ISO 3166-2 state or province code. For example, **CA** in the US or **ON** in Canada. \> Required for the US and Canada.
    "street": "string"  // string, required, maxLength: 3000, The name of the street. Maximum length: 3000 characters. \> The house number should not be included in this field; it should be separately provided via `houseNumberOrName`.
  },
  "brand": "string",  // string, optional, The brand of the card.
  "cardBin": "string",  // string, optional, The bank identification number (BIN) of the card.
  "createdAt": "string",  // string, format: date-time, optional, The date when the recurring details were created.
  "expiryMonth": "string",  // string, optional, The month the card expires.
  "expiryYear": "string",  // string, optional, The last two digits of the year the card expires. For example, **22** for the year 2022.
  "externalResponseCode": "string",  // string, optional, The response code returned by an external system (for example after a provisioning operation).
  "externalTokenReference": "string",  // string, optional, The token reference of a linked token in an external system (for example a network token reference).
  "firstPspReference": "string",  // string, optional, The PSP reference of the first payment that created this recurring detail.
  "holderName": "string",  // string, optional, The unique payment method code.
  "iban": "string",  // string, optional, The IBAN of the bank account.
  "id": "string",  // string, optional, A unique identifier of this stored payment method.
  "issuerName": "string",  // string, optional, The name of the issuer of token or card.
  "lastFour": "string",  // string, optional, The last four digits of the PAN.
  "mandate": {
    "accountIdType": "string",  // string, optional, The type of account identifier for the masked account number.
    "amount": "string",  // string, required, The billing amount (in minor units) of the recurring transactions.
    "amountRule": "max",  // string, optional, enum: "max", "exact", The limitation rule of the billing amount.  Possible values: \* **max**: The transaction amount can not exceed the `amount`.  \* **exact**: The transaction amount should be the same as the `amount`.
    "billingAttemptsRule": "on",  // string, optional, enum: "on", "before", "after", The rule to specify the period, within which the recurring debit can happen, relative to the mandate recurring date.  Possible values:  \* **on**: On a specific date.  \* **before**:  Before and on a specific date.  \* **after**: On and after a specific date.
    "billingDay": "string",  // string, optional, The number of the day, on which the recurring debit can happen. Should be within the same calendar month as the mandate recurring date.  Possible values: 1-31 based on the `frequency`.
    "count": "string",  // string, optional, The number of transactions that can be performed within the given frequency.
    "currency": "string",  // string, required, The three-character [ISO currency code](https://docs.adyen.com/development-resources/currency-codes).
    "endsAt": "string",  // string, required, End date of the billing plan, in YYYY-MM-DD format.
    "frequency": "adhoc",  // string, required, enum: "adhoc", "daily", "weekly", "biWeekly", "monthly", "quarterly", "halfYearly", "yearly", The frequency with which a shopper should be charged.  Possible values: **adhoc**, **daily**, **weekly**, **biWeekly**, **monthly**, **quarterly**, **halfYearly**, **yearly**.
    "mandateId": "string",  // string, required, The unique identifier of the mandate.
    "maskedAccountId": "string",  // string, optional, The masked account number associated with the mandate.
    "minAmount": "string",  // string, optional, For a billing plan where the payment amounts are variable, the minimum amount to charge the shopper for each recurring payment. When a shopper approves the billing plan, they can also specify a maximum amount in their banking app.
    "previousMandateId": "string",  // string, optional, The previous value of the `mandateId`, if the scheme has replaced it.  For UPI mandates, the `mandateId` is the Unique Mandate Number (UMN), which the scheme replaces when the mandate moves to another payment provider. In that case, this field holds the UMN the mandate was registered with before the move.
    "providerId": "string",  // string, required, The provider-specific identifier for this mandate.
    "purposeCode": "string",  // string, optional, The purpose code the mandate is registered with at the scheme.  Possible values for UPI mandates:  \* **14**: The mandate can only be debited by the payment provider that registered it.  \* **AZ**: The mandate can be debited by any payment provider.
    "recurringAmount": "string",  // string, optional, For a billing plan where the payment amount is fixed, the amount the shopper will be charged for each recurring payment.
    "recurringStatement": "string",  // string, optional, maxLength: 35, The text that will be shown on the shopper's bank statement for the recurring payments. We recommend to add a descriptive text about the subscription to let your shoppers recognize your recurring payments. Maximum length: 35 characters.
    "remarks": "string",  // string, optional, Additional remarks or notes about the mandate.
    "retryPolicy": "true",  // string, optional, enum: "true", "false", When set to true, you can retry for failed recurring payments. The default value is true.
    "startsAt": "string",  // string, optional, Start date of the billing plan, in YYYY-MM-DD format. By default, the transaction date.
    "status": "string",  // string, required, The status of the mandate. Examples : active, revoked, completed, expired
    "txVariant": "string"  // string, required, The transaction variant used for this mandate.
  },
  "name": "string",  // string, optional, The display name of the stored payment method.
  "networkTxReference": "string",  // string, optional, Returned in the response if you are not tokenizing with Adyen and are using the Merchant-initiated transactions (MIT) framework from Mastercard or Visa.  This contains either the Mastercard Trace ID or the Visa Transaction ID.
  "opi": {
    "issuerId": "string",  // string, optional, The OPI issuer id.
    "transToken": "string"  // string, optional, The OPI transaction token.
  },
  "ownerName": "string",  // string, optional, The name of the bank account holder.
  "shopperEmail": "string",  // string, optional, The shopper’s email address.
  "shopperReference": "string",  // string, optional, minLength: 3, maxLength: 256, Your reference to uniquely identify this shopper, for example user ID or account ID. The value is case-sensitive and must be at least three characters. \> Your reference must not include personally identifiable information (PII) such as name or email address.
  "supportedRecurringProcessingModels": [  // array of string, optional
    "string"
  ],
  "type": "string"  // string, optional, The type of payment method.
}
```
