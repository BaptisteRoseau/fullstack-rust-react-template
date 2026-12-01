# POST /V4/Charge/CreateToken

| | |
| --- | --- |
| **Method** | `POST` |
| **URL** | `/V4/Charge/CreateToken` |
| **Full URL** | `https://api.systempay.fr/api-payment/V4/Charge/CreateToken` |
| **Auth** | basicAuth |
| **Request Content-Type** | `application/json` |

## Input

### Payload

```jsonc
{
  "currency": "string",  // string, format: currency, required, minLength: 3, maxLength: 3, currency in ISO 4217 uppercase format. (EUR for euro, ...)
  "contrib": "string",  // string, optional, maxLength: 128, e-commerce platform name
  "paymentMethods": [  // array of object, optional
    null
  ],
  "excludedPaymentMethods": [  // array of object, optional
    null
  ],
  "preferredPaymentMethods": [  // array of object, optional
    null
  ],
  "useCase": "SHIPMENT_SINGLE_AUTHORISATION",  // string, optional, minLength: 6, maxLength: 50, enum: "SHIPMENT_SINGLE_AUTHORISATION", "SHIPMENT_MULTIPLE_AUTHORISATION", "PAYMENT", "RECURRING_VARIABLE_TOTAL_AMOUNT", "RECURRING_FIXED_TOTAL_AMOUNT", "REGISTER", "INSTALLMENT", "BILLING_AGREEMENT", "CARD_SECURITY_CODE_STATUS_CHECK", "DECOUPLED_AUTHENTICATION_FALLBACK", "DELAYED_SHIPMENT", "DEVICE_BINDING_STATUS_CHECK", "FIDO_CREDENTIAL_DELETION", "FIDO_CREDENTIAL_REGISTRATION", "MAINTAIN_CARD", "OTHER_USE_CASE", "RESERVATION_AND_RENTAL", "SPLIT_PAYMENT", "TOP_UP", "TRUST_LIST_STATUS_CHECK", "VERIFY_ONLY", Payment use case
  "paymentForms": [  // array of object, optional
    {
      "paymentMethodType": "CARD",  // string, required, maxLength: 64, enum: "CARD", "SDD", payment method type. card by default
      "pan": "string",  // string, required, numeric card pan
      "expiryMonth": 0.0,  // number, required, min: 1, minLength: 1, maxLength: 2, Expiry month
      "expiryYear": 0.0,  // number, required, min: 15, minLength: 2, maxLength: 4, expiry year (2 or 4 digits accepted)
      "securityCode": "string",  // string, optional, numertic card security code (CVV)
      "brand": "VISA",  // string, optional, minLength: 2, maxLength: 16, enum: "VISA", "VISA_DEBIT", "VISA_ELECTRON", "MASTERCARD", "MASTERCARD_DEBIT", "MAESTRO", "AMEX", "CB", "CABAL_DEBIT", card brand if known
      "cardHolderName": "string",  // string, optional, maxLength: 255, Name of the card holder
      "identityDocumentNumber": "string",  // string, optional, maxLength: 255, Official number of identity document
      "identityDocumentType": "DNI"  // string, optional, maxLength: 255, enum: "DNI", "CC", "TI", "CE", "NI", "PS", "DNI_PER", "PAR", "PAS", "LMI", "NAN", "CPF", "CNPJ", "RN", "DE", "TE", Type of identity document
    }
  ],
  "strongAuthentication": "ENABLED",  // string, optional, minLength: 4, maxLength: 8, enum: "ENABLED", "DISABLED", "AUTO", "CHALLENGE_REQUESTED", "CHALLENGE_MANDATE", "DATA_SHARE_ONLY", "NO_PREFERENCE", true if strong authentication has been used to register the paiement (3DS, ...)
  "metadata": null,  // object, optional, maxLength: 16000, key/value custom metadata defined by the merchant
  "customer": {
    "reference": "string",  // string, optional, maxLength: 63, customer merchant reference  (identified by the merchant)
    "email": "string",  // string, required, maxLength: 150, customer email address
    "billingDetails": {
      "title": "string",  // string, optional, maxLength: 63, customer title (Mr, Ms ...)
      "category": "PRIVATE",  // string, optional, maxLength: 7, enum: "PRIVATE", "COMPANY", customer type
      "firstName": "string",  // string, optional, maxLength: 63, customer first name
      "lastName": "string",  // string, optional, maxLength: 63, customer last name
      "phoneNumber": "string",  // string, optional, maxLength: 32, customer land line phone number
      "streetNumber": "string",  // string, optional, maxLength: 64, customer street number
      "address": "string",  // string, optional, maxLength: 255, customer address
      "district": "string",  // string, optional, maxLength: 127, customer district
      "zipCode": "string",  // string, optional, maxLength: 64, customer zip code
      "city": "string",  // string, optional, maxLength: 128, customer city
      "state": "string",  // string, optional, maxLength: 127, customer state
      "country": "string",  // string, format: country, optional, maxLength: 2, customer country (upper case ISO 3166-1 alpha-2)
      "language": "string",  // string, format: customer language (locale), optional, maxLength: 5, language locale
      "cellPhoneNumber": "string",  // string, optional, maxLength: 32, customer cell phone number
      "identityCode": "string",  // string, optional, maxLength: 150, allows each citizen to identify him/herself with a unique ID within a country
      "identityType": "DNI",  // string, optional, maxLength: 3, enum: "DNI", "CC", "TI", "CE", "NI", "PS", "DNI_PER", "PAR", "PAS", "LMI", "NAN", "CPF", "CNPJ", Type of identity document
      "legalName": "string",  // string, optional, maxLength: 100, company name
      "_type": "string"  // string, optional, maxLength: 255, object type name
    },
    "shippingDetails": {
      "category": "PRIVATE",  // string, optional, maxLength: 7, enum: "PRIVATE", "COMPANY", customer type
      "firstName": "string",  // string, optional, maxLength: 63, customer first name
      "lastName": "string",  // string, optional, maxLength: 63, customer last name
      "phoneNumber": "string",  // string, optional, maxLength: 32, customer land line phone number
      "streetNumber": "string",  // string, optional, maxLength: 64, customer street number
      "address": "string",  // string, optional, maxLength: 255, customer address
      "address2": "string",  // string, optional, maxLength: 255, customer additional details address
      "district": "string",  // string, optional, maxLength: 127, customer district
      "zipCode": "string",  // string, optional, maxLength: 64, customer zip code
      "city": "string",  // string, optional, maxLength: 128, customer city
      "state": "string",  // string, optional, maxLength: 127, customer state
      "country": "string",  // string, format: country, optional, maxLength: 2, customer country (upper case ISO 3166-1 alpha-2)
      "deliveryCompanyName": "string",  // string, optional, maxLength: 127, information about the transporteur
      "shippingSpeed": "STANDARD",  // string, optional, enum: "STANDARD", "EXPRESS", "PRIORITY", "TWO_DAYS_OR_MORE_SHIPPING", "OVERNIGHT_SHIPPING", "ELECTRONIC_DELIVERY", "SAME_DAY_SHIPPING", shipping speed
      "shippingMethod": "RECLAIM_IN_SHOP",  // string, optional, maxLength: 24, enum: "RECLAIM_IN_SHOP", "RELAY_POINT", "RECLAIM_IN_STATION", "PACKAGE_DELIVERY_COMPANY", "ETICKET", "CARD_HOLDER_ADDRESS", "VERIFIED_ADDRESS", "NOT_VERIFIED_ADDRESS", "SHIP_TO_STORE", "DIGITAL_GOOD", "ETRAVEL_OR_ETICKET", "OTHER", "PICKUP_POINT", "AUTOMATED_PICKUP_POINT", shipping method
      "legalName": "string",  // string, optional, maxLength: 100, company name
      "identityCode": "string",  // string, optional, maxLength: 255, allows each citizen to identify him/herself with a unique ID within a country
      "_type": "string"  // string, optional, maxLength: 255, object type name
    },
    "shoppingCart": {
      "insuranceAmount": "string",  // string, optional, min: 0, maxLength: 12, insurance amount
      "shippingAmount": "string",  // string, optional, min: 0, maxLength: 12, shipping amount
      "taxAmount": 0,  // integer, optional, min: 0, maxLength: 12, tax amount
      "cartItemInfo": [  // array of object, optional
        {
          "productLabel": "string",  // string, optional, maxLength: 255, productLabel
          "productType": "FOOD_AND_GROCERY",  // string, optional, maxLength: 23, enum: "FOOD_AND_GROCERY", "AUTOMOTIVE", "ENTERTAINMENT", "HOME_AND_GARDEN", "HOME_APPLIANCE", "AUCTION_AND_GROUP_BUYING", "FLOWERS_AND_GIFTS", "COMPUTER_AND_SOFTWARE", "HEALTH_AND_BEAUTY", "SERVICE_FOR_INDIVIDUAL", "SERVICE_FOR_BUSINESS", "SPORTS", "CLOTHING_AND_ACCESSORIES", "TRAVEL", "HOME_AUDIO_PHOTO_VIDEO", "TELEPHONY", product type
          "productRef": "string",  // string, optional, maxLength: 64, product ref
          "productQty": 0,  // integer, optional, min: 0, minLength: 1, maxLength: 12, product qty
          "productAmount": "string",  // string, optional, maxLength: 12, product amount
          "productVat": "string"  // string, optional, maxLength: 12, tax amount
        }
      ],
      "_type": "string"  // string, optional, maxLength: 255, object type name
    },
    "ipAddress": "string",  // string, optional, customer IP address (reserved for PCI usage)
    "_type": "string"  // string, optional, maxLength: 255, object type name
  },
  "orderId": "string",  // string, optional, maxLength: 64, order reference defined by the merchant
  "transactionOptions": {
    "cardOptions": {
      "paymentSource": "EC",  // string, optional, maxLength: 5, enum: "EC", "MOTO", "CC", "OTHER", "MAIL_ORDER", "TELEPHONE_ORDER", Transaction source
      "mid": "string",  // string, optional, maxLength: 128, merchant identification number
      "mids": null,  // object, optional, Force the MID by network to use for the transaction
      "retry": 0  // integer, optional, min: 0, maxLength: 1, retries allowed on the payment form, default 3
    },
    "_type": "string"  // string, optional, maxLength: 255, object type name
  },
  "ipnTargetUrl": "string",  // string, optional, url to call after the payment process, to notify Instant Payment Notification (IPN)
  "fingerPrintId": "string",  // string, optional, maxLength: 255, unique session identifier
  "formTokenVersion": 1,  // integer, optional, minLength: 1, maxLength: 4, enum: 1, 2, 3, 4, expected formToken version
  "subMerchantDetails": {
    "companyType": "string",  // string, optional, maxLength: 60, The SubMerchant company type
    "legalNumber": "string",  // string, optional, maxLength: 24, The SubMerchant legal number
    "name": "string",  // string, required, maxLength: 255, The SubMerchant name
    "url": "string",  // string, format: uri, optional, maxLength: 128, The SubMerchant url
    "phoneNumber": "string",  // string, optional, maxLength: 32, The SubMerchant phone number
    "address1": "string",  // string, optional, maxLength: 255, The SubMerchant address1
    "address2": "string",  // string, optional, maxLength: 255, The SubMerchant address2
    "zip": "string",  // string, optional, maxLength: 64, The SubMerchant zip
    "city": "string",  // string, optional, maxLength: 128, The SubMerchant city
    "country": "string",  // string, optional, maxLength: 64, The SubMerchant country
    "mcc": "string",  // string, optional, minLength: 4, maxLength: 4, The SubMerchant mcc
    "mid": "string",  // string, optional, maxLength: 64, The SubMerchant mid
    "softDescriptor": "string",  // string, optional, maxLength: 255, The SubMerchant softDescriptor
    "state": "string"  // string, optional, maxLength: 128, The SubMerchant state
  },
  "payload": {
    "type": "string",  // string, required, maxLength: 255, The payload type
    "data": null  // object, required, key/value data defined by the merchant
  },
  "formAction": "REGISTER"  // string, optional, minLength: 7, maxLength: 50, enum: "REGISTER", "CUSTOMER_WALLET", determine if we will create a token from the transaction
}
```

## Response 200

**Response Content-Type:** `application/json`

Always HTTP 200. Check `status`: SUCCESS or ERROR. On ERROR, `answer` holds
errorCode and errorMessage.

```jsonc
{
  "status": "SUCCESS",  // string, optional, enum: "SUCCESS", "ERROR"
  "answer": {
    "formToken": "string",  // string, required, maxLength: 16000, related formToken
    "_type": "string"  // string, required, maxLength: 255, object type name
  }
}
```
