# POST /paymentLinks

## Extensions

| Extension | Value |
| --- | --- |
| `sortIndex` | `1` |
| `methodName` | `paymentLinks` |

| | |
| --- | --- |
| **Method** | `POST` |
| **URL** | `/paymentLinks` |
| **Full URL** | `https://checkout-test.adyen.com/v72/paymentLinks` |
| **Auth** | BasicAuth; ApiKeyAuth |
| **Request Content-Type** | `application/json` |

## Input

### Payload

```jsonc
{
  "allowedPaymentMethods": [  // array of string, optional
    "string"
  ],
  "amount": {
    "currency": "string",  // string, required, minLength: 3, maxLength: 3, The three-character [ISO currency code](https://docs.adyen.com/development-resources/currency-codes#currency-codes) of the amount.
    "value": 0  // integer (int64), required, The numeric value of the amount, in [minor units](https://docs.adyen.com/development-resources/currency-codes#minor-units).
  },
  "applicationInfo": {
    "adyenLibrary": {
      "name": "string",  // string, optional, Name of the field. For example, Name of External Platform.
      "version": "string"  // string, optional, Version of the field. For example, Version of External Platform.
    },
    "adyenPaymentSource": {
      "name": "string",  // string, optional, Name of the field. For example, Name of External Platform.
      "version": "string"  // string, optional, Version of the field. For example, Version of External Platform.
    },
    "externalPlatform": {
      "integrator": "string",  // string, optional, External platform integrator.
      "name": "string",  // string, optional, Name of the field. For example, Name of External Platform.
      "version": "string"  // string, optional, Version of the field. For example, Version of External Platform.
    },
    "merchantApplication": {
      "name": "string",  // string, optional, Name of the field. For example, Name of External Platform.
      "version": "string"  // string, optional, Version of the field. For example, Version of External Platform.
    },
    "merchantDevice": {
      "os": "string",  // string, optional, Operating system running on the merchant device.
      "osVersion": "string",  // string, optional, Version of the operating system on the merchant device.
      "reference": "string"  // string, optional, Merchant device reference.
    },
    "shopperInteractionDevice": {
      "locale": "string",  // string, optional, Locale on the shopper interaction device.
      "os": "string",  // string, optional, Operating system running on the shopper interaction device.
      "osVersion": "string"  // string, optional, Version of the operating system on the shopper interaction device.
    }
  },
  "billingAddress": {
    "city": "string",  // string, required, maxLength: 3000, The name of the city. Maximum length: 3000 characters.
    "country": "string",  // string, required, The two-character ISO-3166-1 alpha-2 country code. For example, **US**. \> If you don't know the country or are not collecting the country from the shopper, provide `country` as `ZZ`.
    "houseNumberOrName": "string",  // string, required, maxLength: 3000, The number or name of the house. Maximum length: 3000 characters.
    "postalCode": "string",  // string, required, A maximum of five digits for an address in the US, or a maximum of ten characters for an address in all other countries.
    "stateOrProvince": "string",  // string, optional, The two-character ISO 3166-2 state or province code. For example, **CA** in the US or **ON** in Canada. \> Required for the US and Canada.
    "street": "string"  // string, required, maxLength: 3000, The name of the street. Maximum length: 3000 characters. \> The house number should not be included in this field; it should be separately provided via `houseNumberOrName`.
  },
  "blockedPaymentMethods": [  // array of string, optional
    "string"
  ],
  "captureDelayHours": 0,  // integer (int32), optional, The delay between the authorisation and scheduled auto-capture, specified in hours.
  "countryCode": "string",  // string, optional, maxLength: 100, The shopper's two-letter country code.
  "dateOfBirth": "string",  // string, format: date, optional, The shopper's date of birth.  Format [ISO-8601](https://www.w3.org/TR/NOTE-datetime): YYYY-MM-DD
  "deliverAt": "string",  // string, format: date-time, optional, The date and time when the purchased goods should be delivered.  [ISO 8601](https://www.w3.org/TR/NOTE-datetime) format: YYYY-MM-DDThh:mm:ss+TZD, for example, **2020-12-18T10:15:30+01:00**.
  "deliveryAddress": {
    "city": "string",  // string, required, maxLength: 3000, The name of the city. Maximum length: 3000 characters.
    "country": "string",  // string, required, The two-character ISO-3166-1 alpha-2 country code. For example, **US**. \> If you don't know the country or are not collecting the country from the shopper, provide `country` as `ZZ`.
    "houseNumberOrName": "string",  // string, required, maxLength: 3000, The number or name of the house. Maximum length: 3000 characters.
    "postalCode": "string",  // string, required, A maximum of five digits for an address in the US, or a maximum of ten characters for an address in all other countries.
    "stateOrProvince": "string",  // string, optional, The two-character ISO 3166-2 state or province code. For example, **CA** in the US or **ON** in Canada. \> Required for the US and Canada.
    "street": "string"  // string, required, maxLength: 3000, The name of the street. Maximum length: 3000 characters. \> The house number should not be included in this field; it should be separately provided via `houseNumberOrName`.
  },
  "description": "string",  // string, optional, A short description visible on the payment page. Maximum length: 280 characters.
  "expiresAt": "string",  // string, format: date-time, optional, The date when the payment link expires.  [ISO 8601](https://www.w3.org/TR/NOTE-datetime) format with time zone offset: YYYY-MM-DDThh:mm:ss+TZD, for example, **2020-12-18T10:15:30+01:00**.  The maximum expiry date is 70 days after the payment link is created.  If not provided, the payment link expires 24 hours after it was created.
  "fundOrigin": {
    "billingAddress": {
      "city": "string",  // string, required, maxLength: 3000, The name of the city. Maximum length: 3000 characters.
      "country": "string",  // string, required, The two-character ISO-3166-1 alpha-2 country code. For example, **US**. \> If you don't know the country or are not collecting the country from the shopper, provide `country` as `ZZ`.
      "houseNumberOrName": "string",  // string, required, maxLength: 3000, The number or name of the house. Maximum length: 3000 characters.
      "postalCode": "string",  // string, required, A maximum of five digits for an address in the US, or a maximum of ten characters for an address in all other countries.
      "stateOrProvince": "string",  // string, optional, The two-character ISO 3166-2 state or province code. For example, **CA** in the US or **ON** in Canada. \> Required for the US and Canada.
      "street": "string"  // string, required, maxLength: 3000, The name of the street. Maximum length: 3000 characters. \> The house number should not be included in this field; it should be separately provided via `houseNumberOrName`.
    },
    "shopperEmail": "string",  // string, optional, The email address of the person funding the money.
    "shopperName": {
      "firstName": "string",  // string, required, maxLength: 80, The first name.
      "lastName": "string"  // string, required, maxLength: 80, The last name.
    },
    "telephoneNumber": "string",  // string, optional, The phone number of the person funding the money.
    "walletIdentifier": "string"  // string, optional, The unique identifier of the wallet where the funds are coming from.
  },
  "fundRecipient": {
    "IBAN": "string",  // string, optional, The IBAN of the bank account where the funds are being transferred to.
    "billingAddress": {
      "city": "string",  // string, required, maxLength: 3000, The name of the city. Maximum length: 3000 characters.
      "country": "string",  // string, required, The two-character ISO-3166-1 alpha-2 country code. For example, **US**. \> If you don't know the country or are not collecting the country from the shopper, provide `country` as `ZZ`.
      "houseNumberOrName": "string",  // string, required, maxLength: 3000, The number or name of the house. Maximum length: 3000 characters.
      "postalCode": "string",  // string, required, A maximum of five digits for an address in the US, or a maximum of ten characters for an address in all other countries.
      "stateOrProvince": "string",  // string, optional, The two-character ISO 3166-2 state or province code. For example, **CA** in the US or **ON** in Canada. \> Required for the US and Canada.
      "street": "string"  // string, required, maxLength: 3000, The name of the street. Maximum length: 3000 characters. \> The house number should not be included in this field; it should be separately provided via `houseNumberOrName`.
    },
    "paymentMethod": {
      "billingSequenceNumber": "string",  // string, optional, The sequence number for the debit. For example, send **2** if this is the second debit for the subscription. The sequence number is included in the notification sent to the shopper.
      "brand": "string",  // string, optional, Secondary brand of the card. For example: **plastix**, **hmclub**.
      "checkoutAttemptId": "string",  // string, optional, The checkout attempt identifier.
      "cupsecureplus.smscode": "string",  // string, optional
      "cvc": "string",  // string, optional, The card verification code. Only collect raw card data if you are [fully PCI compliant](https://docs.adyen.com/development-resources/pci-dss-compliance-guide).
      "encryptedCard": "string",  // string, optional, maxLength: 40000, Only include this for JSON Web Encryption (JWE) implementations. The JWE-encrypted card details.
      "encryptedCardNumber": "string",  // string, optional, maxLength: 15000, The encrypted card number.
      "encryptedExpiryMonth": "string",  // string, optional, maxLength: 15000, The encrypted card expiry month.
      "encryptedExpiryYear": "string",  // string, optional, maxLength: 15000, The encrypted card expiry year.
      "encryptedPassword": "string",  // string, optional, maxLength: 15000, This field contains an encrypted, one-time password or an authentication code provided by the cardholder.
      "encryptedSecurityCode": "string",  // string, optional, maxLength: 15000, The encrypted card verification code.
      "expiryMonth": "string",  // string, optional, The card expiry month. Only collect raw card data if you are [fully PCI compliant](https://docs.adyen.com/development-resources/pci-dss-compliance-guide).
      "expiryYear": "string",  // string, optional, The card expiry year. Only collect raw card data if you are [fully PCI compliant](https://docs.adyen.com/development-resources/pci-dss-compliance-guide).
      "fastlaneData": "string",  // string, optional, The encoded fastlane data blob
      "fundingSource": "credit",  // string, optional, enum: "credit", "debit", "prepaid", The funding source that should be used when multiple sources are available. For Brazilian combo cards, by default the funding source is credit. To use debit, set this value to **debit**.
      "holderName": "string",  // string, optional, maxLength: 15000, The name of the card holder.
      "networkPaymentReference": "string",  // string, optional, The transaction identifier from card schemes. This is the [`networkTxReference`](https://docs.adyen.com/api-explorer/Checkout/latest/post/payments#responses-200-additionalData-ResponseAdditionalDataCommon-networkTxReference) from the response to the first payment.
      "number": "string",  // string, optional, The card number. Only collect raw card data if you are [fully PCI compliant](https://docs.adyen.com/development-resources/pci-dss-compliance-guide).
      "recurringDetailReference": "string",  // string, optional, This is the `recurringDetailReference` returned in the response when you created the token.
      "sdkData": "string",  // string, optional, maxLength: 50000, Base64-encoded JSON object containing SDK related parameters required by the SDK
      "shopperNotificationReference": "string",  // string, optional, The `shopperNotificationReference` returned in the response when you requested to notify the shopper. Used only for recurring payments in India.
      "srcCorrelationId": "string",  // string, optional, An identifier used for the Click to Pay transaction.
      "srcDigitalCardId": "string",  // string, optional, The SRC reference for the Click to Pay token.
      "srcScheme": "string",  // string, optional, The scheme that is being used for Click to Pay.
      "srcTokenReference": "string",  // string, optional, The reference for the Click to Pay token.
      "storeClickToPayProfile": false,  // boolean, optional, When enrolling a new user, this field determines whether to store the shopper's card in their Click to Pay profile. When this is set to **True**, the request must include `shopperEmail`, `shopperName`, and `telephoneNumber`.
      "storedPaymentMethodId": "string",  // string, optional, maxLength: 64, This is the `recurringDetailReference` returned in the response when you created the token.
      "threeDS2SdkVersion": "string",  // string, optional, maxLength: 12, Required for mobile integrations. Version of the 3D Secure 2 mobile SDK.
      "type": "bcmc"  // string, optional, enum: "bcmc", "scheme", "networkToken", "giftcard", "card", "clicktopay", Default payment method details. Common for scheme payment methods, and for simple payment method details.
    },
    "shopperEmail": "string",  // string, optional, The email address of the shopper.
    "shopperName": {
      "firstName": "string",  // string, required, maxLength: 80, The first name.
      "lastName": "string"  // string, required, maxLength: 80, The last name.
    },
    "shopperReference": "string",  // string, optional, minLength: 3, maxLength: 256, Required for recurring payments.  Your reference to uniquely identify this shopper, for example user ID or account ID. The value is case-sensitive and must be at least three characters. \> Your reference must not include personally identifiable information (PII) such as name or email address.
    "storedPaymentMethodId": "string",  // string, optional, maxLength: 64, This is the `recurringDetailReference` returned in the response when you created the token.
    "subMerchant": {
      "city": "string",  // string, optional, The city of the sub-merchant's address. \* Format: Alphanumeric \* Maximum length: 13 characters
      "country": "string",  // string, optional, The three-letter country code of the sub-merchant's address. For example, **BRA** for Brazil.  \* Format: [ISO 3166-1 alpha-3](https://en.wikipedia.org/wiki/ISO_3166-1_alpha-3) \* Fixed length: 3 characters
      "mcc": "string",  // string, optional, The sub-merchant's 4-digit Merchant Category Code (MCC).  \* Format: Numeric \* Fixed length: 4 digits
      "name": "string",  // string, optional, The name of the sub-merchant. Based on scheme specifications, this value will overwrite the shopper statement  that will appear in the card statement. \* Format: Alphanumeric \* Maximum length: 22 characters
      "taxId": "string"  // string, optional, The tax ID of the sub-merchant. \* Format: Numeric \* Fixed length: 11 digits for the CPF or 14 digits for the CNPJ
    },
    "telephoneNumber": "string",  // string, optional, The telephone number of the shopper.
    "walletIdentifier": "string",  // string, optional, The unique identifier for the wallet the funds are being transferred to. You can use the shopper reference or any other identifier.
    "walletOwnerTaxId": "string",  // string, optional, The tax identifier of the person receiving the funds.
    "walletPurpose": "identifiedBoleto"  // string, optional, enum: "identifiedBoleto", "transferDifferentWallet", "transferOwnWallet", "transferSameWallet", "unidentifiedBoleto", The purpose of a digital wallet transaction.
  },
  "installmentOptions": null,  // object, optional, A set of key-value pairs that specifies the installment options available per payment method. The key must be a payment method name in lowercase. For example, **card** to specify installment options for all cards, or **visa** or **mc**. The value must be an object containing the installment options.
  "lineItems": [  // array of LineItem, optional
    {
      "amountExcludingTax": 0,  // integer (int64), optional, Item amount excluding the tax, in [minor units](https://docs.adyen.com/development-resources/currency-codes/#minor-units).
      "amountIncludingTax": 0,  // integer (int64), optional, Item amount including the tax, in [minor units](https://docs.adyen.com/development-resources/currency-codes/#minor-units).
      "brand": "string",  // string, optional, Brand of the item.
      "color": "string",  // string, optional, Color of the item.
      "description": "string",  // string, optional, maxLength: 10000, Description of the line item.
      "id": "string",  // string, optional, ID of the line item.
      "imageUrl": "string",  // string, optional, Link to the picture of the purchased item.
      "itemCategory": "string",  // string, optional, Item category, used by the payment methods PayPal and Ratepay.
      "manufacturer": "string",  // string, optional, Manufacturer of the item.
      "marketplaceSellerId": "string",  // string, optional, Marketplace seller id.
      "productUrl": "string",  // string, optional, Link to the purchased item.
      "quantity": 0,  // integer (int64), optional, Number of items.
      "receiverEmail": "string",  // string, optional, Email associated with the given product in the basket (usually in electronic gift cards).
      "returnShippingCompany": "string",  // string, optional, Shipping company handling the return of the item.
      "returnTrackingNumber": "string",  // string, optional, Tracking number for the return of the item.
      "returnTrackingUri": "string",  // string, optional, Tracking URI for the return of the item.
      "riskCategory": "string",  // string, optional, An optional, free-text category for the item to be used in the risk evaluation. When provided, Protect uses this value to evaluate custom risk rules.
      "shippingCompany": "string",  // string, optional, Shipping company handling the delivery of the item.
      "shippingMethod": "string",  // string, optional, Shipping method used to deliver the item.
      "size": "string",  // string, optional, Size of the item.
      "sku": "string",  // string, optional, Stock keeping unit.
      "taxAmount": 0,  // integer (int64), optional, Tax amount, in [minor units](https://docs.adyen.com/development-resources/currency-codes/#minor-units).
      "taxPercentage": 0,  // integer (int64), optional, Tax percentage, represented as a [basis point](https://en.wikipedia.org/wiki/Basis_point) integer. For example: \- **530** for 5.3% (five point three percent)  \- **2100** for 21% (twenty-one percent)
      "trackingNumber": "string",  // string, optional, Tracking number for the delivery of the item.
      "trackingUri": "string",  // string, optional, Tracking URI for the delivery of the item.
      "upc": "string"  // string, optional, Universal Product Code.
    }
  ],
  "manualCapture": false,  // boolean, optional, Indicates if the payment must be [captured manually](https://docs.adyen.com/online-payments/capture).
  "mcc": "string",  // string, optional, maxLength: 16, The [merchant category code](https://en.wikipedia.org/wiki/Merchant_category_code) (MCC) is a four-digit number, which relates to a particular market segment. This code reflects the predominant activity that is conducted by the merchant.
  "merchantAccount": "string",  // string, required, The merchant account identifier for which the payment link is created.
  "merchantOrderReference": "string",  // string, optional, maxLength: 1000, This reference allows linking multiple transactions to each other for reporting purposes (for example, order auth-rate). The reference should be unique per billing cycle.
  "metadata": null,  // object, optional, maxLength: 80, Metadata consists of entries, each of which includes a key and a value. Limitations: \* Maximum 20 key-value pairs per request. Otherwise, error "177" occurs: "Metadata size exceeds limit" \* Maximum 20 characters per key. Otherwise, error "178" occurs: "Metadata key size exceeds limit" \* A key cannot have the name `checkout.linkId`. Any value that you provide with this key is going to be replaced by the real payment link ID.
  "platformChargebackLogic": {
    "behavior": "deductFromOneBalanceAccount",  // string, optional, enum: "deductFromOneBalanceAccount", "deductAccordingToSplitRatio", "deductFromLiableAccount", The method of handling the chargeback.  Possible values: **deductFromLiableAccount**, **deductFromOneBalanceAccount**, **deductAccordingToSplitRatio**.
    "costAllocationAccount": "string",  // string, optional, The unique identifier of the balance account to which the chargeback fees are booked. By default, the chargeback fees are booked to your liable balance account.
    "targetAccount": "string"  // string, optional, The unique identifier of the balance account against which the disputed amount is booked.  Required if `behavior` is **deductFromOneBalanceAccount**.
  },
  "recurringProcessingModel": "CardOnFile",  // string, optional, maxLength: 50, enum: "CardOnFile", "Subscription", "UnscheduledCardOnFile", Defines a recurring payment type. Required when `storePaymentMethodMode` is set to **askForConsent** or **enabled**. Possible values: \* **Subscription** – A transaction for a fixed or variable amount, which follows a fixed schedule. \* **CardOnFile** – With a card-on-file (CoF) transaction, card details are stored to enable one-click or omnichannel journeys, or simply to streamline the checkout process. Any subscription not following a fixed schedule is also considered a card-on-file transaction. \* **UnscheduledCardOnFile** – An unscheduled card-on-file (UCoF) transaction is a transaction that occurs on a non-fixed schedule and/or has variable amounts. For example, automatic top-ups when a cardholder's balance drops below a certain amount.
  "reference": "string",  // string, required, A reference that is used to uniquely identify the payment in future communications about the payment status.
  "requiredShopperFields": [  // array of string, optional
    "billingAddress"
  ],
  "returnUrl": "string",  // string, optional, maxLength: 8000, Website URL used for redirection after payment is completed. If provided, a **Continue** button will be shown on the payment page. If shoppers select the button, they are redirected to the specified URL.
  "reusable": false,  // boolean, optional, Indicates whether the payment link can be reused for multiple payments. If not provided, this defaults to **false** which means the link can be used for one successful payment only.
  "riskData": {
    "clientData": "string",  // string, optional, maxLength: 5000, Contains client-side data, like the device fingerprint, cookies, and specific browser settings.
    "customFields": null,  // object, optional, Any custom fields used as part of the input to configured risk rules.
    "fraudOffset": 0,  // integer (int32), optional, An integer value that is added to the normal fraud score. The value can be either positive or negative.
    "profileReference": "string"  // string, optional, The risk profile to assign to this payment. When left empty, the merchant-level account's default risk profile will be applied.
  },
  "shopperEmail": "string",  // string, optional, maxLength: 500, The shopper's email address.
  "shopperLocale": "string",  // string, optional, maxLength: 32, The language to be used in the payment page, specified by a combination of a language and country code. For example, `en-US`.  For a list of shopper locales that Pay by Link supports, refer to [Language and localization](https://docs.adyen.com/unified-commerce/pay-by-link/payment-links/api#language).
  "shopperName": {
    "firstName": "string",  // string, required, maxLength: 80, The first name.
    "lastName": "string"  // string, required, maxLength: 80, The last name.
  },
  "shopperReference": "string",  // string, optional, minLength: 3, maxLength: 256, Your reference to uniquely identify this shopper, for example user ID or account ID. The value is case-sensitive and must be at least three characters. \> Your reference must not include personally identifiable information (PII) such as name or email address.
  "shopperStatement": "string",  // string, optional, maxLength: 10000, The text to be shown on the shopper's bank statement. We recommend sending a maximum of 22 characters, otherwise banks might truncate the string. Allowed characters: **a-z**, **A-Z**, **0-9**, spaces, and special characters **. , ' _ - ? + * /**.
  "showRemovePaymentMethodButton": true,  // boolean, optional, Set to **false** to hide the button that lets the shopper remove a stored payment method.
  "socialSecurityNumber": "string",  // string, optional, maxLength: 32, The shopper's social security number.
  "splitCardFundingSources": false,  // boolean, optional, Boolean value indicating whether the card payment method should be split into separate debit and credit options.
  "splits": [  // array of Split, optional
    {
      "account": "string",  // string, optional, The unique identifier of the account to which the split amount is booked. Required if `type` is **MarketPlace** or **BalanceAccount**.  \* [Classic Platforms integration](https://docs.adyen.com/classic-platforms): The [`accountCode`](https://docs.adyen.com/api-explorer/Account/latest/post/updateAccount#request-accountCode) of the account to which the split amount is booked. \* [Balance Platform](https://docs.adyen.com/adyen-for-platforms-model): The [`balanceAccountId`](https://docs.adyen.com/api-explorer/balanceplatform/latest/get/balanceAccounts/_id_#path-id) of the account to which the split amount is booked.
      "amount": {
        "currency": "string",  // string, optional, minLength: 3, maxLength: 3, The three-character [ISO currency code](https://docs.adyen.com/development-resources/currency-codes). By default, this is the original payment currency.
        "value": 0  // integer (int64), required, The value of the split amount, in [minor units](https://docs.adyen.com/development-resources/currency-codes).
      },
      "description": "string",  // string, optional, Your description for the split item.
      "reference": "string",  // string, optional, Your unique reference for the part of the payment booked to the specified `account`.  This is required if `type` is **MarketPlace** ([Classic Platforms integration](https://docs.adyen.com/classic-platforms)) or **BalanceAccount** ([Balance Platform](https://docs.adyen.com/adyen-for-platforms-model)).  For the other types, we also recommend providing a **unique** reference so you can reconcile the split and the associated payment in the transaction overview and in the reports.
      "type": "AcquiringFees"  // string, required, enum: "AcquiringFees", "AdyenCommission", "AdyenFees", "AdyenMarkup", "BalanceAccount", "Commission", "Default", "Interchange", "MarketPlace", "PaymentFee", "Remainder", "SchemeFee", "Surcharge", "Tip", "TopUp", "VAT", The part of the payment you want to book to the specified `account`.  Possible values for the [Balance Platform](https://docs.adyen.com/adyen-for-platforms-model): \* **BalanceAccount**: Books part of the payment (specified in `amount`) to the specified `account`. \* Transaction fees types that you can book to the specified `account`: \* **AcquiringFees**: The aggregated amount of the interchange and scheme fees. \* **PaymentFee**: The aggregated amount of all transaction fees. \* **AdyenFees**: The aggregated amount of Adyen's commission and markup fees. \* **AdyenCommission**: The transaction fees due to Adyen under [blended rates](https://www.adyen.com/knowledge-hub/interchange-fees-explained). \* **AdyenMarkup**: The transaction fees due to Adyen under [Interchange ++ pricing](https://www.adyen.com/knowledge-hub/interchange-fees-explained). \* **Interchange**: The fees paid to the issuer for each payment made with the card network. \* **SchemeFee**: The fees paid to the card scheme for using their network.  \* **Commission**: Your platform's commission on the payment (specified in `amount`), booked to your liable balance account. \* **Remainder**: The amount left over after a currency conversion, booked to the specified `account`. \* **Surcharge**: The payment acceptance fee imposed by the card scheme or debit network provider, paid by your user's customer. \* **TopUp**: Allows you and your users to top up balance accounts using direct debit, card payments, or other payment methods. \* **VAT**: The value-added tax charged on the payment, booked to your platforms liable balance account. \* **Default**: In very specific use cases, allows you to book the specified `amount` to the specified `account`. For more information, contact Adyen support.  Possible values for the [Classic Platforms integration](https://docs.adyen.com/classic-platforms): **Commission**, **Default**, **MarketPlace**, **PaymentFee**, **VAT**.
    }
  ],
  "store": "string",  // string, optional, The physical store, for which this payment is processed.
  "storePaymentMethodMode": "askForConsent",  // string, optional, enum: "askForConsent", "disabled", "enabled", Indicates if the details of the payment method will be stored for the shopper. Possible values: \* **disabled** – No details will be stored (default). \* **askForConsent** – If the `shopperReference` is provided, the Drop-in/Component shows a checkbox where the shopper can select to store their payment details for card payments. \* **enabled** – If the `shopperReference` is provided, the details will be stored without asking the shopper for consent.  When set to **askForConsent** or **enabled**, you must also include the `recurringProcessingModel` parameter.
  "telephoneNumber": "string",  // string, optional, maxLength: 32, The shopper's telephone number. The phone number must include a plus sign (+) and a country code (1-3 digits), followed by the number (4-15 digits). If the value you provide does not follow the guidelines, we do not submit it for authentication. \> Required for Visa and JCB transactions that require 3D Secure 2 authentication, if you did not include the `shopperEmail`.
  "themeId": "string",  // string, optional, A [theme](https://docs.adyen.com/unified-commerce/pay-by-link/payment-links/api#themes) to customize the appearance of the payment page. If not specified, the payment page is rendered according to the theme set as default in your Customer Area.
  "threeDS2RequestData": {
    "homePhone": {
      "cc": "string",  // string, optional, minLength: 1, maxLength: 3, Country code. Length: 1–3 digits.
      "subscriber": "string"  // string, optional, maxLength: 15, Subscriber number. Length: 4-15  digits.
    },
    "mobilePhone": {
      "cc": "string",  // string, optional, minLength: 1, maxLength: 3, Country code. Length: 1–3 digits.
      "subscriber": "string"  // string, optional, maxLength: 15, Subscriber number. Length: 4-15  digits.
    },
    "threeDSRequestorChallengeInd": "01",  // string, optional, enum: "01", "02", "03", "04", "05", "06", Indicates whether a challenge is requested for this transaction. Possible values: \* **01** — No preference \* **02** — No challenge requested \* **03** — Challenge requested (3DS Requestor preference) \* **04** — Challenge requested (Mandate) \* **05** — No challenge (transactional risk analysis is already performed) \* **06** — Data Only
    "workPhone": {
      "cc": "string",  // string, optional, minLength: 1, maxLength: 3, Country code. Length: 1–3 digits.
      "subscriber": "string"  // string, optional, maxLength: 15, Subscriber number. Length: 4-15  digits.
    }
  }
}
```

## Response 201

**Response Content-Type:** `application/json`

Created - the request has succeeded.

### Response Headers (201)

| Header | Type | Description |
| --- | --- | --- |
| `Idempotency-Key` | string | The idempotency key used for processing the request. Present if the key was provided in the request. |

See [PaymentLinkResponse](../../schemas/payment-link-response.md)

## Response 400

**Response Content-Type:** `application/json`

Bad Request - a problem reading or understanding the request.

See [ServiceError](../../schemas/service-error.md)

## Response 401

**Response Content-Type:** `application/json`

Unauthorized - authentication required.

See [ServiceError](../../schemas/service-error.md)

## Response 403

**Response Content-Type:** `application/json`

Forbidden - insufficient permissions to process the request.

See [ServiceError](../../schemas/service-error.md)

## Response 422

**Response Content-Type:** `application/json`

Unprocessable Entity - a request validation error.

### Response Headers (422)

| Header | Type | Description |
| --- | --- | --- |
| `Idempotency-Key` | string | The idempotency key used for processing the request. Present if the key was provided in the request. |

See [ServiceError](../../schemas/service-error.md)

## Response 500

**Response Content-Type:** `application/json`

Internal Server Error - the server could not process the request.

See [ServiceError](../../schemas/service-error.md)
