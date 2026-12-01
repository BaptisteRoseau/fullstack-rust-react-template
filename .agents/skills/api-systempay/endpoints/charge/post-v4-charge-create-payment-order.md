# POST /V4/Charge/CreatePaymentOrder

| | |
| --- | --- |
| **Method** | `POST` |
| **URL** | `/V4/Charge/CreatePaymentOrder` |
| **Full URL** | `https://api.systempay.fr/api-payment/V4/Charge/CreatePaymentOrder` |
| **Auth** | basicAuth |
| **Request Content-Type** | `application/json` |

## Input

### Payload

```jsonc
{
  "amount": 0,  // integer, required, min: 0, minLength: 1, maxLength: 12, amount. should be a positive integer (1234 for 12.34 euro)
  "currency": "string",  // string, format: currency, required, minLength: 3, maxLength: 3, currency in ISO 4217 uppercase format. (EUR for euro, ...)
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
  "formAction": "PAYMENT",  // string, optional, minLength: 7, maxLength: 50, enum: "PAYMENT", "REGISTER", "REGISTER_UPDATE", "REGISTER_PAY", "REGISTER_UPDATE_PAY", "ASK_REGISTER_PAY", determine if we will create a token from the transaction
  "paymentMethodToken": "string",  // string, optional, minLength: 1, maxLength: 50, previously captured payment method token
  "metadata": null,  // object, optional, maxLength: 16000, key/value custom metadata defined by the merchant
  "locale": "string",  // string, optional, minLength: 5, maxLength: 5, Message locale, if this parameter is not specified, it will be deduced from the recipient phone number or the shop parameters
  "strongAuthentication": "ENABLED",  // string, optional, minLength: 4, maxLength: 8, enum: "ENABLED", "DISABLED", "AUTO", "CHALLENGE_REQUESTED", "CHALLENGE_MANDATE", "DATA_SHARE_ONLY", "NO_PREFERENCE", true if strong authentication has been used to register the paiement (3DS, ...)
  "orderId": "string",  // string, optional, maxLength: 64, order reference defined by the merchant
  "channelOptions": {
    "channelType": "MAIL",  // string, optional, enum: "MAIL", "URL", "SMS", "WHATSAPP", "IVR", "INVOICE", Payment order transmission channel type
    "mailOptions": {
      "subject": "string",  // string, optional, mail subject
      "body": "string",  // string, optional, mail body
      "template": "string",  // string, optional, mail template
      "recipient": "string",  // string, format: email, required, mail recipient
      "bcc": "string"  // string, optional, mail blind carbon copy recipient
    },
    "smsOptions": {
      "phoneNumber": "string",  // string, required, Mobile phone target phone number
      "message": "string"  // string, optional, Contenu du message envoyé par SMS. Peut contenir des paramètres %url%
    },
    "whatsAppOptions": {
      "phoneNumber": "string"  // string, required, WhatsApp target phone number
    },
    "ivrOptions": {
      "ivrPaymentOrderId": "string"  // string, optional, minLength: 4, maxLength: 20, The IVR payment order reference.
    },
    "urlOptions": {
      "generateQRCode": false,  // boolean, optional, Indicates if a QRCode must be generated
      "qrCodeSize": 0  // integer, optional, min: 55, Size of the QRCode
    }
  },
  "paymentReceiptEmail": "string",  // string, format: email, optional, mail used to send the receipt
  "taxRate": 0.0,  // number, optional, tax rate
  "taxAmount": 0,  // integer, optional, min: 0, maxLength: 12, tax amount
  "expirationDate": "string",  // string, format: date-time, optional, Date until which the Link will remain valid in accordance with the ISO-8601. Can not be earlier than the current date and can not exceed 90 days
  "transactionOptions": {
    "cardOptions": {
      "manualValidation": "YES",  // string, optional, maxLength: 3, enum: "YES", "NO", card validation mode. NO by default
      "captureDelay": 0,  // integer, optional, min: 0, maxLength: 3, delay to apply to a capture date
      "installmentNumber": 0,  // integer, optional, min: 0, maxLength: 2, quantity of installments to apply
      "mids": null  // object, optional, Force the MID by network to use for the transaction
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
  "dataCollectionForm": false,  // boolean, optional, Indicates that we want to use a form to complete some information
  "allowDCFAmountUpdate": "NONE",  // string, optional, minLength: 4, maxLength: 18, enum: "NONE", "LOWER", "GREATER", "LOWER_AND_GREATER", Determine if the amount could be changed
  "paymentMethods": [  // array of string, optional
    "string"
  ],
  "merchantComment": false,  // string, optional, The creator this Link (phone number or email address)
  "acquirerTransientData": null,  // object, optional, key/value custom metadata defined by the merchant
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
  "returnMode": "NONE",  // string, optional, enum: "NONE", "GET", "POST", Allows to specify the data transmission method used while returning to the merchant website.
  "returnUrl": "string",  // string, optional, maxLength: 255, Default URL to where the buyer will be redirected after having clicked on Return to shop.
  "cancelUrl": "string",  // string, optional, maxLength: 255, URL where the buyer will be redirected after having clicked on Cancel and return to shop before proceeding to payment.
  "successUrl": "string",  // string, optional, maxLength: 255, URL where the buyer will be redirected in case of an accepted payment after having clicked on Return to shop.
  "refusedUrl": "string",  // string, optional, maxLength: 255, URL where the buyer will be redirected in case of a declined payment after having clicked on Return to shop.
  "errorUrl": "string",  // string, optional, maxLength: 255, URL where the buyer will be redirected in case of an internal processing error.
  "postWalletUrl": "string",  // string, optional, maxLength: 255, URL to which the buyer will be redirected during a payment via a wallet in two steps.
  "ipnTargetUrl": "string",  // string, optional, maxLength: 255, URL of the page to notify at the end of payment.
  "redirectSuccessTimeout": 0,  // integer, optional, min: 0, Delay in seconds before automatic redirection to the merchant site at the end of a accepted payment.
  "redirectErrorTimeout": 0,  // integer, optional, min: 0, Delay in seconds before automatic redirection to the merchant site at the end of a refused payment.
  "useCase": "PAYMENT"  // string, optional, minLength: 6, maxLength: 50, enum: "PAYMENT", "SHIPMENT_SINGLE_AUTHORISATION", "SHIPMENT_MULTIPLE_AUTHORISATION", "RECURRING_VARIABLE_TOTAL_AMOUNT", "RECURRING_FIXED_TOTAL_AMOUNT", "INSTALLMENT", "BILLING_AGREEMENT", "RESERVATION_AND_RENTAL", "TOP_UP", Payment order use case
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
    "paymentOrderId": "string",  // string, optional, minLength: 32, maxLength: 32, The payment order unique ID
    "paymentURL": "string",  // string, format: uri, optional, The payment order URL
    "paymentOrderStatus": "RUNNING",  // string, optional, minLength: 4, maxLength: 8, enum: "RUNNING", "PAID", "REFUSED", "EXPIRED", "TREATED", Status of the payment order
    "creationDate": "string",  // string, format: date-time, optional, Payment order creation date
    "updateDate": "string",  // string, format: date-time, optional, Payment order last update date
    "amount": 0,  // integer, required, min: 0, minLength: 1, maxLength: 12, amount. should be a positive integer (1234 for 12.34 euro)
    "currency": "string",  // string, format: currency, required, minLength: 3, maxLength: 3, currency in ISO 4217 uppercase format. (EUR for euro, ...)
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
    "formAction": "PAYMENT",  // string, optional, minLength: 7, maxLength: 50, enum: "PAYMENT", "REGISTER", "REGISTER_UPDATE", "REGISTER_PAY", "REGISTER_UPDATE_PAY", "ASK_REGISTER_PAY", determine if we will create a token from the transaction
    "paymentMethodToken": "string",  // string, optional, minLength: 1, maxLength: 50, previously captured payment method token
    "metadata": null,  // object, optional, maxLength: 16000, key/value custom metadata defined by the merchant
    "locale": "string",  // string, optional, minLength: 5, maxLength: 5, Message locale, if this parameter is not specified, it will be deduced from the recipient phone number or the shop parameters
    "strongAuthentication": "ENABLED",  // string, optional, minLength: 4, maxLength: 8, enum: "ENABLED", "DISABLED", "AUTO", "CHALLENGE_REQUESTED", "CHALLENGE_MANDATE", "DATA_SHARE_ONLY", "NO_PREFERENCE", true if strong authentication has been used to register the paiement (3DS, ...)
    "orderId": "string",  // string, optional, maxLength: 64, order reference defined by the merchant
    "channelDetails": {
      "channelType": "MAIL",  // string, required, enum: "MAIL", "URL", "SMS", "WHATSAPP", "IVR", "INVOICE", Payment order transmission channel type
      "mailDetails": {
        "subject": "string",  // string, optional, mail subject
        "body": "string",  // string, optional, mail body
        "recipient": "string",  // string, optional, mail recipient
        "bcc": "string",  // string, optional, mail blind carbon copy recipient
        "_type": "string"  // string, optional, maxLength: 255, object type name
      },
      "smsDetails": {
        "phoneNumber": "string",  // string, optional, Mobile phone target phone number
        "message": "string",  // string, optional, Contenu du message envoyé par SMS. Peut contenir des paramètres %url%
        "_type": "string"  // string, optional, maxLength: 255, object type name
      },
      "whatsappDetails": {
        "phoneNumber": "string",  // string, optional, WhatsApp target phone number
        "_type": "string"  // string, required, maxLength: 255, object type name
      },
      "ivrDetails": {
        "ivrPaymentOrderId": "string",  // string, optional, minLength: 4, maxLength: 20, The IVR payment order reference.
        "_type": "string"  // string, optional, maxLength: 255, object type name
      },
      "urlDetails": {
        "qrCode": "string",  // string, optional, Image of the QRCode encoded in base64
        "_type": "string"  // string, optional, maxLength: 255, object type name
      }
    },
    "paymentReceiptEmail": "string",  // string, optional, mail used to send the receipt
    "taxRate": 0.0,  // number, optional, tax rate
    "taxAmount": 0,  // integer, optional, min: 0, maxLength: 12, tax amount
    "expirationDate": "string",  // string, format: date-time, optional, Date until which the Link will remain valid in accordance with the ISO-8601. Can not be earlier than the current date and can not exceed 90 days
    "transactionDetails": {
      "cardDetails": {
        "manualValidation": "YES",  // string, optional, maxLength: 3, enum: "YES", "NO", card validation mode. NO by default
        "captureDelay": 0,  // integer, optional, min: 0, maxLength: 3, delay to apply to a capture date
        "installmentNumber": 0,  // integer, optional, min: 0, maxLength: 2, quantity of installments to apply
        "_type": "string"  // string, optional, maxLength: 255, object type name
      },
      "installmentDetails": {
        "firstAmount": 0,  // integer, optional, min: 1, minLength: 1, maxLength: 12, amount of the first installment. should be a positive integer (1234 for 12.34 euro)
        "count": 0,  // integer, optional, min: 2, minLength: 1, maxLength: 3, quantity of installments
        "period": 0,  // integer, optional, min: 1, minLength: 1, maxLength: 4, period between each installments
        "schedules": [  // array of object, optional
          {
            "amount": 0,  // integer, optional, min: 1, minLength: 1, maxLength: 12, amount of the installment. should be a positive integer (1234 for 12.34 euro)
            "date": "string",  // string, format: date-time, optional, minLength: 25, maxLength: 25, creation date-time
            "delayAfterFirstPayment": 0  // integer, optional, min: 1, maxLength: 4, delay to apply to the installment after the first payment in days
          }
        ],
        "_type": "string"  // string, optional, maxLength: 255, object type name
      },
      "_type": "string"  // string, optional, maxLength: 255, object type name
    },
    "dataCollectionForm": false,  // boolean, optional, Indicates that we want to use a form to complete some information
    "allowDCFAmountUpdate": "NONE",  // string, optional, enum: "NONE", "LOWER", "GREATER", "LOWER_AND_GREATER", Allow the updating of the amount in the DCF
    "merchantComment": false,  // string, optional, The creator this Link (phone number or email address)
    "message": "string",  // string, optional, Payment order content message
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
    "returnMode": "NONE",  // string, optional, enum: "NONE", "GET", "POST", Allows to specify the data transmission method used while returning to the merchant website.
    "returnUrl": "string",  // string, optional, maxLength: 255, Default URL to where the buyer will be redirected after having clicked on Return to shop.
    "cancelUrl": "string",  // string, optional, maxLength: 255, URL where the buyer will be redirected after having clicked on Cancel and return to shop before proceeding to payment.
    "successUrl": "string",  // string, optional, maxLength: 255, URL where the buyer will be redirected in case of an accepted payment after having clicked on Return to shop.
    "refusedUrl": "string",  // string, optional, maxLength: 255, URL where the buyer will be redirected in case of a declined payment after having clicked on Return to shop.
    "errorUrl": "string",  // string, optional, maxLength: 255, URL where the buyer will be redirected in case of an internal processing error.
    "postWalletUrl": "string",  // string, optional, maxLength: 255, URL to which the buyer will be redirected during a payment via a wallet in two steps.
    "ipnTargetUrl": "string",  // string, optional, maxLength: 255, URL of the page to notify at the end of payment.
    "redirectSuccessTimeout": 0,  // integer, optional, min: 0, Delay in seconds before automatic redirection to the merchant site at the end of a accepted payment.
    "redirectErrorTimeout": 0  // integer, optional, min: 0, Delay in seconds before automatic redirection to the merchant site at the end of a refused payment.
  }
}
```
