# POST /V4/Charge/CreatePayment

| | |
| --- | --- |
| **Method** | `POST` |
| **URL** | `/V4/Charge/CreatePayment` |
| **Full URL** | `https://api.systempay.fr/api-payment/V4/Charge/CreatePayment` |
| **Auth** | basicAuth |
| **Request Content-Type** | `application/json` |

## Input

### Payload

```jsonc
{
  "amount": 0,  // integer, required, min: 0, minLength: 1, maxLength: 12, amount. should be a positive integer (1234 for 12.34 euro)
  "currency": "string",  // string, format: currency, required, minLength: 3, maxLength: 3, currency in ISO 4217 uppercase format. (EUR for euro, ...)
  "formTokenVersion": 1,  // integer, optional, minLength: 1, maxLength: 4, enum: 1, 2, 3, 4, expected formToken version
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
  "paymentMethodToken": "string",  // string, optional, minLength: 1, maxLength: 50, previously captured payment method token
  "paymentForms": [  // array of object, optional
    {
      "paymentMethodType": "CARD",  // string, required, maxLength: 64, enum: "CARD", "SDD", payment method type. card by default
      "pan": "string",  // string, required, numeric card pan
      "expiryMonth": 0.0,  // number, required, min: 1, minLength: 1, maxLength: 2, Expiry month
      "expiryYear": 0.0,  // number, required, min: 15, minLength: 2, maxLength: 4, expiry year (2 or 4 digits accepted)
      "securityCode": "string",  // string, optional, numertic card security code (CVV)
      "brand": "VISA",  // string, optional, minLength: 2, maxLength: 16, enum: "VISA", "VISA_DEBIT", "VISA_ELECTRON", "MASTERCARD", "MASTERCARD_DEBIT", "MAESTRO", "AMEX", "CB", "CABAL_DEBIT", card brand if known
      "installmentNumber": 0,  // integer, optional, min: 0, maxLength: 2, quantity of installments to apply
      "firstInstallmentDelay": 0,  // integer, optional, min: 0, maxLength: 2, delay to apply to the first installment in months
      "overridePaymentCinematic": "DIRECT",  // string, optional, minLength: 6, maxLength: 17, enum: "DIRECT", "PRE_AUTO", "IMMEDIATE_CAPTURE", "DELAYED_CAPTURE", update payment cinematic for south america acquirers
      "paymentMethodToken": "string",  // string, optional, minLength: 1, maxLength: 50, previously captured payment method token
      "cardHolderName": "string",  // string, optional, maxLength: 255, Name of the card holder
      "identityDocumentNumber": "string",  // string, optional, maxLength: 255, Official number of identity document
      "identityDocumentType": "DNI",  // string, optional, maxLength: 255, enum: "DNI", "CC", "TI", "CE", "NI", "PS", "DNI_PER", "PAR", "PAS", "LMI", "NAN", "CPF", "CNPJ", "RN", "DE", "TE", Type of identity document
      "track1": "string",  // string, optional, Track1 for proximity payment
      "track2": "string",  // string, optional, Track2 for proximity payment
      "track3": "string",  // string, optional, Track3 for proximity payment
      "wallet": "APPLE_PAY"  // string, optional, enum: "APPLE_PAY", "GOOGLEPAY", "SAMSUNG_PAY", Wallet type
    }
  ],
  "strongAuthentication": "ENABLED",  // string, optional, minLength: 4, maxLength: 8, enum: "ENABLED", "DISABLED", "AUTO", "CHALLENGE_REQUESTED", "CHALLENGE_MANDATE", "DATA_SHARE_ONLY", "NO_PREFERENCE", true if strong authentication has been used to register the paiement (3DS, ...)
  "metadata": null,  // object, optional, maxLength: 16000, key/value custom metadata defined by the merchant
  "customer": {
    "reference": "string",  // string, optional, maxLength: 63, customer merchant reference  (identified by the merchant)
    "email": "string",  // string, optional, maxLength: 150, customer email address
    "accountDetails": {
      "nbPurchaseAccount": "string",  // string, optional, maxLength: 4, The ACS transaction Id from the previous authentication
      "paymentMethodRegistrationAttempts": "string",  // string, optional, maxLength: 3, Number of registration attempts of the payment method during the last 24 hours
      "suspiciousActivity": "NO_SUSPICIOUS_ACTIVITY",  // string, optional, enum: "NO_SUSPICIOUS_ACTIVITY", "SUSPICIOUS_ACTIVITY", Indicates if the merchant has detected fraudulent activities for this customer in the past
      "lastDayTransactionsCount": "string",  // string, optional, maxLength: 3, Number of transactions during the last 24 hours
      "addressMatch": "Y",  // string, optional, enum: "Y", "N", Shipping address matches billing address
      "authenticationData": "string",  // string, optional, maxLength: 2048, 3DS Requestor Authentication Data
      "authenticationMethod": "GUEST",  // string, optional, enum: "GUEST", "PERSONAL_CREDENTIALS", "FEDERATED_CREDENTIALS", "ISSUER_CREDENTIALS", "EXTERNAL_CREDENTIALS", "FIDO_CREDENTIALS", Authentication method on merchant site
      "authenticationDateTime": "string",  // string, format: date-time, optional, 3DS Requestor Authentication Timestamp (UTC)
      "paymentMethodCreateDate": "string",  // string, format: date-time, optional, Date of payment method creation in the customer account
      "creationDate": "string",  // string, format: date-time, optional, Creation date of the customer account
      "_type": "string"  // string, optional, maxLength: 255, object type name
    },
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
      "manualValidation": "YES",  // string, optional, maxLength: 3, enum: "YES", "NO", card validation mode. NO by default
      "captureDelay": 0,  // integer, optional, min: 0, maxLength: 3, delay to apply to a capture date
      "firstInstallmentDelay": 0,  // integer, optional, min: 0, maxLength: 2, delay to apply to the first installment in months
      "installmentNumber": 0,  // integer, optional, min: 0, maxLength: 2, quantity of installments to apply
      "retry": 0,  // integer, optional, min: 0, maxLength: 1, retries allowed on the payment form, default 3
      "debitCreditSelector": "DEBIT",  // string, optional, minLength: 4, maxLength: 5, enum: "DEBIT", "CREDIT", Use card as debit or credit card
      "initiatedTransactionIndicator": "M101",  // string, optional, minLength: 4, maxLength: 4, enum: "M101", "M102", "M103", "M104", "C101", "C102", "C103", "C104", initiated transaction indicator
      "restrictedInstallments": [  // array of object, optional
        null
      ],
      "initialIssuerTransactionIdentifier": "string"  // string, optional, initial issuer transaction identifier
    },
    "installmentOptions": {
      "firstAmount": 0,  // integer, optional, min: 1, minLength: 1, maxLength: 12, amount of the first installment. should be a positive integer (1234 for 12.34 euro)
      "count": 0,  // integer, optional, min: 2, minLength: 1, maxLength: 3, quantity of installments
      "period": 0,  // integer, optional, min: 1, minLength: 1, maxLength: 4, period between each installments
      "schedules": [  // array of object, optional
        {
          "amount": 0,  // integer, optional, min: 1, minLength: 1, maxLength: 12, amount of the installment. should be a positive integer (1234 for 12.34 euro)
          "date": "string",  // string, format: date-time, optional, minLength: 25, maxLength: 25, creation date-time
          "delayAfterFirstPayment": 0  // integer, optional, min: 1, maxLength: 4, delay to apply to the installment after the first payment in days
        }
      ]
    }
  },
  "ipnTargetUrl": "string",  // string, optional, maxLength: 255, url to call after the payment process, to notify Instant Payment Notification (IPN)
  "acquirerTransientData": null,  // object, optional, key/value custom metadata defined by the merchant
  "overridePaymentCinematic": "DIRECT",  // string, optional, minLength: 6, maxLength: 17, enum: "DIRECT", "PRE_AUTO", "IMMEDIATE_CAPTURE", "DELAYED_CAPTURE", update payment cinematic for south america acquirers
  "formAction": "ASK_REGISTER_PAY",  // string, optional, minLength: 7, maxLength: 50, enum: "ASK_REGISTER_PAY", "PAYMENT", "REGISTER_PAY", "SILENT", "CUSTOMER_WALLET", determine if we will create a token from the transaction
  "fingerPrintId": "string",  // string, optional, maxLength: 255, unique session identifier
  "taxRate": 0.0,  // number, optional, tax rate
  "taxAmount": 0,  // integer, optional, min: 0, maxLength: 12, tax amount
  "merchantPostUrlSuccess": "string",  // string, optional, Merchant post url success
  "merchantPostUrlRefused": "string",  // string, optional, Merchant post url refused
  "device": {
    "deviceType": "BROWSER",  // string, required, enum: "BROWSER", Device Type
    "acceptHeader": "string",  // string, required, minLength: 1, maxLength: 2048, Browser Accept Header Value
    "userAgent": "string",  // string, required, minLength: 1, maxLength: 255, Browser User Agent Header Value
    "ip": "string",  // string, optional, Browser IP Header Value
    "javaEnabled": true,  // boolean, required, Browser Java Support
    "language": "string",  // string, required, Browser Active Language
    "colorDepth": "1",  // string, required, enum: "1", "2", "3", "4", "5", "8", "12", "15", "16", "18", "24", "30", "32", "36", "48", Browser Color Depth
    "screenHeight": 0,  // integer, required, Browser Screen Height
    "screenWidth": 0,  // integer, required, Browser Screen Width
    "timeZoneOffset": 0  // integer, required, Browser Time Zone Offset
  },
  "instructionResult": {
    "name": "CHALLENGE",  // string, required, enum: "CHALLENGE", "FINGERPRINT", Instruction Name
    "value": "string",  // string, required, JWT Instruction Result or simple text error code
    "protocol": {
      "name": "THREEDS",  // string, required, enum: "THREEDS", "PROCESOS_DINERS", "OSB", "OTHER", Protocol name
      "version": "string",  // string, required, Protocol version
      "network": "CB",  // string, optional, enum: "CB", "VISA", "MASTERCARD", "AMEX_SAFEKEY", "COFINOGA", "EMVCO", "ELO", "JSECURE", "PROCESOS_DINERS", "PROTECTBUY", "OSB", "UNION_PAY", The authentication network's name
      "challengePreference": "NO_PREFERENCE",  // string, required, enum: "NO_PREFERENCE", "NO_CHALLENGE_REQUESTED", "NO_CHALLENGE_REQUESTED_TRA", "CHALLENGE_REQUESTED", "CHALLENGE_MANDATED", "CB_SCORING", "DATA_ONLY", "DATA_SHARE_ONLY", "ASK_WHITELISTING", "NO_CHALLENGE_REQUESTED_SCA_ALREADY_PERFORMED", "NO_CHALLENGE_REQUESTED_WHITELIST", "NO_CHALLENGE_REQUESTED_LOW_VALUE", "NO_CHALLENGE_REQUESTED_SCP", "DEVICE_BINDING", "SOFT_DECLINE", "THREE_RI", Challenge preference
      "simulation": false,  // boolean, required, Simulation mode
      "_type": "V4/Charge/Authenticate/Protocol"  // string, optional, The type
    },
    "_type": "string"  // string, optional, The type
  },
  "operationSessionId": "string",  // string, optional, minLength: 32, maxLength: 32, session id of the current operation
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
  "useCase": "SHIPMENT_SINGLE_AUTHORISATION",  // string, optional, minLength: 6, maxLength: 50, enum: "SHIPMENT_SINGLE_AUTHORISATION", "SHIPMENT_MULTIPLE_AUTHORISATION", "PAYMENT", "RECURRING_VARIABLE_TOTAL_AMOUNT", "RECURRING_FIXED_TOTAL_AMOUNT", "REGISTER", "INSTALLMENT", "BILLING_AGREEMENT", "CARD_SECURITY_CODE_STATUS_CHECK", "DECOUPLED_AUTHENTICATION_FALLBACK", "DELAYED_SHIPMENT", "DEVICE_BINDING_STATUS_CHECK", "FIDO_CREDENTIAL_DELETION", "FIDO_CREDENTIAL_REGISTRATION", "MAINTAIN_CARD", "OTHER_USE_CASE", "RESERVATION_AND_RENTAL", "SPLIT_PAYMENT", "TOP_UP", "TRUST_LIST_STATUS_CHECK", "VERIFY_ONLY", Payment use case
  "merchantInitiatedTransactionType": "FIRST",  // string, optional, maxLength: 6, enum: "FIRST", "REPEAT", Reccuring type
  "transactionInitiator": "CUSTOMER",  // string, optional, minLength: 8, maxLength: 8, enum: "CUSTOMER", "MERCHANT", the merchant or the customer initiated the payment
  "customerInteraction": true  // boolean, optional, Indicates if the merchant want an interaction with the payer or not
}
```

## Response 200

**Response Content-Type:** `application/json`

Always HTTP 200. Check `status`: SUCCESS or ERROR. On ERROR, `answer` holds
errorCode and errorMessage.

```jsonc
{
  "status": "SUCCESS",  // string, optional, enum: "SUCCESS", "ERROR"
  "answer": null  // any, optional
}
```
