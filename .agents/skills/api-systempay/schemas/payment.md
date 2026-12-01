# Payment

Payment object is used by createPayment (with token) and merchant IPN

```jsonc
{
  "shopId": "string",  // string, required, minLength: 8, maxLength: 8, transaction shop id
  "orderCycle": "CLOSED",  // string, required, minLength: 4, maxLength: 6, enum: "CLOSED", "OPEN", current status of the transaction order.
  "orderStatus": "RUNNING",  // string, required, minLength: 4, maxLength: 14, enum: "RUNNING", "PAID", "UNPAID", "PARTIALLY_PAID", transaction simple status
  "orderDetails": {
    "orderTotalAmount": 0,  // integer, required, min: 0, minLength: 1, maxLength: 12, amount. should be a positive integer (1234 for 12.34 euro)
    "orderEffectiveAmount": 0,  // integer, optional, min: 0, minLength: 1, maxLength: 12, amount. should be a positive integer (1234 for 12.34 euro)
    "orderCurrency": "string",  // string, format: currency, required, minLength: 3, maxLength: 3, currency in ISO 4217 uppercase format. (EUR for euro, ...)
    "mode": "TEST",  // string, required, minLength: 4, maxLength: 10, enum: "TEST", "PRODUCTION", TEST if transaction was created using test keys, or PRODUCTION
    "orderId": "string",  // string, required, maxLength: 64, order reference defined by the merchant
    "_type": "string"  // string, required, maxLength: 255, object type name
  },
  "customer": {
    "reference": "string",  // string, required, maxLength: 80, customer merchant reference
    "email": "string",  // string, required, maxLength: 64, customer email address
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
    "extraDetails": {
      "ipAddress": "string",  // string, required, maxLength: 40, payment form customer ip address
      "fingerPrintId": "string",  // string, required, maxLength: 128, unique session identifier
      "browserUserAgent": "string",  // string, required, customer browser user agent header
      "browserAccept": "string",  // string, required, customer browser accepte header
      "_type": "string"  // string, required, maxLength: 255, object type name
    },
    "shoppingCart": {
      "insuranceAmount": 0,  // integer, required, min: 0, insurance amount
      "shippingAmount": 0,  // integer, required, min: 0, shipping amount
      "taxAmount": 0,  // integer, required, min: 0, tax amount
      "cartItemInfo": [  // array of object, required
        {
          "productLabel": "string",  // string, optional, maxLength: 255, productLabel
          "productType": "FOOD_AND_GROCERY",  // string, optional, maxLength: 23, enum: "FOOD_AND_GROCERY", "AUTOMOTIVE", "ENTERTAINMENT", "HOME_AND_GARDEN", "HOME_APPLIANCE", "AUCTION_AND_GROUP_BUYING", "FLOWERS_AND_GIFTS", "COMPUTER_AND_SOFTWARE", "HEALTH_AND_BEAUTY", "SERVICE_FOR_INDIVIDUAL", "SERVICE_FOR_BUSINESS", "SPORTS", "CLOTHING_AND_ACCESSORIES", "TRAVEL", "HOME_AUDIO_PHOTO_VIDEO", "TELEPHONY", product type
          "productRef": "string",  // string, optional, maxLength: 64, product ref
          "productQty": 0,  // integer, optional, min: 0, minLength: 1, maxLength: 12, product qty
          "productAmount": "string",  // string, optional, maxLength: 12, product amount
          "productVat": "string"  // string, optional, maxLength: 12, tax amount
        }
      ],
      "_type": "string"  // string, required, maxLength: 255, object type name
    },
    "_type": "string"  // string, required, maxLength: 255, object type name
  },
  "serverDate": "string",  // string, required, maxLength: 25, web service server datetime
  "transactions": [  // array of object, required
    {
      "shopId": "string",  // string, optional, minLength: 8, maxLength: 8, transaction shop id
      "uuid": "string",  // string, required, minLength: 32, maxLength: 32, transaction uuid
      "paymentMethodType": "CARD",  // string, required, maxLength: 64, enum: "CARD", "SDD", payment method type. card by default
      "paymentMethodToken": "string",  // string, required, minLength: 1, maxLength: 50, payment method token
      "detailedStatus": "AUTHORISED_TO_VALIDATE",  // string, required, minLength: 5, maxLength: 22, enum: "AUTHORISED_TO_VALIDATE", "AUTHORISED", "PRE_AUTHORISED", "ACCEPTED", "REFUSED", "ERROR", "CAPTURED", "CANCELLED", "WAITING_AUTHORISATION", "CAPTURE_FAILED", "WAITING_FOR_PAYMENT", "REFUND_TO_RETRY", transaction detailed status
      "status": "RUNNING",  // string, required, minLength: 4, maxLength: 14, enum: "RUNNING", "PAID", "UNPAID", "PARTIALLY_PAID", transaction simple status
      "amount": 0,  // integer, required, min: 0, minLength: 1, maxLength: 12, amount. should be a positive integer (1234 for 12.34 euro)
      "currency": "string",  // string, format: currency, required, minLength: 3, maxLength: 3, currency in ISO 4217 uppercase format. (EUR for euro, ...)
      "creationDate": "string",  // string, format: date-time, required, minLength: 25, maxLength: 25, creation date-time
      "errorCode": "string",  // string, required, minLength: 7, maxLength: 7, Last error code generated by the transaction
      "errorMessage": "string",  // string, required, maxLength: 127, Information or error message
      "detailedErrorCode": "string",  // string, required, maxLength: 127, Last error code generated by the transaction
      "detailedErrorMessage": "string",  // string, required, maxLength: 127, detailed information or error message
      "effectiveStrongAuthentication": "ENABLED",  // string, required, minLength: 7, maxLength: 8, enum: "ENABLED", "DISABLED", true if strong authentication has been used to register the paiement (3DS, ...)
      "metadata": null,  // object, required, maxLength: 16000, key/value custom metadata defined by the merchant
      "transactionDetails": {
        "liabilityShift": "YES",  // string, required, minLength: 2, maxLength: 3, enum: "YES", "NO", liability shift
        "mid": "string",  // string, required, maxLength: 128, merchant identification number
        "effectiveAmount": 0,  // integer, required, minLength: 1, maxLength: 12, amount transmitted to the acquier. should be an integer (1234 for 12.34 euro). can differ from amount when a currency conversion has been done
        "sequenceNumber": 0,  // integer, required, minLength: 1, maxLength: 6, takes the value of the sequence number in case of an installment payment created via a payment form
        "effectiveCurrency": "string",  // string, format: currency, required, minLength: 3, maxLength: 3, effectiveAmount currency (upper case ISO 4217)
        "creationContext": "CHARGE",  // string, required, minLength: 6, maxLength: 12, enum: "CHARGE", "REFUND", "DUPLICATE", "INSTALLMENT", "VERIFICATION", operation type for the current transaction
        "parentTransactionUuid": "string",  // string, required, minLength: 32, maxLength: 32, transaction uuid
        "cardDetails": {
          "paymentSource": "EC",  // string, required, minLength: 2, maxLength: 5, enum: "EC", "MOTO", "CC", "OTHER", "CARD_PRESENT", "INSTORE", "APP", "MAIL_ORDER", "TELEPHONE_ORDER", Transaction source
          "manualValidation": "YES",  // string, required, maxLength: 3, enum: "YES", "NO", card validation mode. NO by default
          "expectedCaptureDate": "string",  // string, format: date, required, minLength: 21, maxLength: 25, Change the expected capture date of a transaction
          "effectiveBrand": "string",  // string, required, maxLength: 127, credit-card brand
          "pan": "string",  // string, required, minLength: 10, maxLength: 19, obfuscated pan
          "expiryMonth": 0.0,  // number, required, min: 1, minLength: 1, maxLength: 2, Expiry month
          "expiryYear": 0.0,  // number, required, min: 15, minLength: 2, maxLength: 4, expiry year (2 or 4 digits accepted)
          "country": "string",  // string, format: country, required, maxLength: 2, issuing country (upper case ISO 3166-1 alpha-2)
          "issuerCode": 0,  // integer, required, maxLength: 5, issuing bank code
          "issuerName": "string",  // string, optional, maxLength: 255, issuing bank label
          "effectiveProductCode": "string",  // string, required, maxLength: 3, card product code
          "paymentMethodSource": "NEW",  // string, required, minLength: 3, maxLength: 5, enum: "NEW", "TOKEN", where the payment method come from
          "legacyTransId": "string",  // string, optional, transaction id
          "cardHolderName": "string",  // string, optional, maxLength: 255, Name of the card holder
          "cardHolderPan": "string",  // string, optional, minLength: 10, maxLength: 19, obfuscated pan
          "cardHolderExpiryMonth": 0.0,  // number, optional, min: 1, minLength: 1, maxLength: 2, Expiry month
          "cardHolderExpiryYear": 0.0,  // number, optional, min: 15, minLength: 2, maxLength: 4, expiry year (2 or 4 digits accepted)
          "identityDocumentType": "string",  // string, optional, maxLength: 255, Type of identity document
          "identityDocumentNumber": "string",  // string, optional, maxLength: 255, Official number of identity document
          "legacyTransDate": "string",  // string, optional, submission date of the transaction
          "productCategory": "C",  // string, optional, maxLength: 1, enum: "C", "D", "P", Product category of the card
          "nature": "E",  // string, optional, maxLength: 1, enum: "E", "P", Nature of the card
          "authorizationResponse": {
            "amount": 0,  // integer, required, minLength: 1, maxLength: 12, amount. should be an integer (1234 for 12.34 euro)
            "currency": "string",  // string, format: currency, required, minLength: 3, maxLength: 3, currency (upper case ISO 4217)
            "authorizationDate": "string",  // string, format: date-time, required, minLength: 25, maxLength: 25, creation date-time
            "authorizationNumber": "string",  // string, required, minLength: 6, maxLength: 17, number of the authorization
            "authorizationResult": "string",  // string, required, maxLength: 127, authorization result code
            "authorizationMode": "MARK",  // string, required, minLength: 4, maxLength: 4, enum: "MARK", "FULL", mode (context) of the authorization
            "acquirerDetailedAuthLabel": "string",  // string, optional, Acquirer detailed auth label
            "MTTApprovedUnderThreshold": "string",  // string, optional, MTT Approved under threshold
            "MTTTokenPAR": "string",  // string, optional, MTT token
            "merchantAdviceCode": "string",  // string, optional, Merchant advice code
            "_type": "string"  // string, required, maxLength: 255, object type name
          },
          "markAuthorizationResponse": {
            "amount": 0,  // integer, required, minLength: 1, maxLength: 12, amount. should be an integer (1234 for 12.34 euro)
            "currency": "string",  // string, format: currency, required, minLength: 3, maxLength: 3, currency (upper case ISO 4217)
            "authorizationDate": "string",  // string, format: date-time, required, minLength: 25, maxLength: 25, creation date-time
            "authorizationNumber": "string",  // string, required, minLength: 6, maxLength: 17, number of the authorization
            "authorizationResult": "string",  // string, required, maxLength: 127, authorization result code
            "acquirerDetailedAuthLabel": "string",  // string, optional, Acquirer detailed auth label
            "MTTApprovedUnderThreshold": "string",  // string, optional, MTT Approved under threshold
            "MTTTokenPAR": "string",  // string, optional, MTT token
            "merchantAdviceCode": "string",  // string, optional, Merchant advice code
            "_type": "string"  // string, required, maxLength: 255, object type name
          },
          "captureResponse": {
            "captureDate": "string",  // string, format: date-time, required, minLength: 25, maxLength: 25, capture date-time
            "captureFileNumber": "string",  // string, required, maxLength: 10, number of the authorization
            "refundAmount": 0,  // integer, required, minLength: 1, maxLength: 12, amount that has already been refunded in the smallest currency unit.
            "refundCurrency": "string",  // string, format: currency, required, minLength: 3, maxLength: 3, refund currency (upper case ISO 4217)
            "effectiveRefundAmount": 0,  // integer, optional, minLength: 1, maxLength: 12, amount that has already been refunded in the smallest currency unit, in the original currency.
            "effectiveRefundCurrency": "string",  // string, format: currency, optional, minLength: 3, maxLength: 3, original refund currency (upper case ISO 4217)
            "_type": "string"  // string, required, maxLength: 255, object type name
          },
          "threeDSResponse": {
            "authenticationResultData": {
              "transactionCondition": "COND_3D_SUCCESS",  // string, required, enum: "COND_3D_SUCCESS", "COND_3D_FAILURE", "COND_3D_ERROR", "COND_3D_NOTENROLLED", "COND_3D_ATTEMPT", "COND_SSL", 3DS authentication response status
              "enrolled": "YES",  // string, required, enum: "YES", "NO", "UNKNOWN", card enrollment status
              "status": "YES",  // string, required, enum: "YES", "NO", "UNKNOWN", "ATTEMPT", card owner authentication result
              "eci": "string",  // string, required, MID category
              "xid": "string",  // string, required, 3DS authentication id
              "cavvAlgorithm": "HMAC",  // string, required, enum: "HMAC", "CVV", "CVV_ATN", "SPA", algorithm used for cavv encryption
              "cavv": "string",  // string, required, Cardholder Authentication Verification Value
              "signValid": "string",  // string, required, ACS authentication signature
              "brand": "string",  // string, required, card brand
              "_type": "string"  // string, required, maxLength: 255, object type name
            },
            "_type": "string"  // string, required, maxLength: 255, object type name
          },
          "authenticationResponse": {
            "id": "string",  // string, format: uuid, required, minLength: 36, maxLength: 36, Authentication Unique Identifier
            "operationSessionId": "string",  // string, format: uuid, optional, minLength: 32, maxLength: 32, session id of the current operation
            "protocol": {
              "name": "THREEDS",  // string, required, enum: "THREEDS", "PROCESOS_DINERS", "OSB", "OTHER", Protocol name
              "version": "string",  // string, required, Protocol version
              "network": "CB",  // string, optional, enum: "CB", "VISA", "MASTERCARD", "AMEX_SAFEKEY", "COFINOGA", "EMVCO", "ELO", "JSECURE", "PROCESOS_DINERS", "PROTECTBUY", "OSB", "UNION_PAY", The authentication network's name
              "challengePreference": "NO_PREFERENCE",  // string, required, enum: "NO_PREFERENCE", "NO_CHALLENGE_REQUESTED", "NO_CHALLENGE_REQUESTED_TRA", "CHALLENGE_REQUESTED", "CHALLENGE_MANDATED", "CB_SCORING", "DATA_ONLY", "DATA_SHARE_ONLY", "ASK_WHITELISTING", "NO_CHALLENGE_REQUESTED_SCA_ALREADY_PERFORMED", "NO_CHALLENGE_REQUESTED_WHITELIST", "NO_CHALLENGE_REQUESTED_LOW_VALUE", "NO_CHALLENGE_REQUESTED_SCP", "DEVICE_BINDING", "SOFT_DECLINE", "THREE_RI", Challenge preference
              "simulation": false,  // boolean, required, Simulation mode
              "_type": "V4/Charge/Authenticate/Protocol"  // string, optional, The type
            },
            "value": {
              "authenticationType": "CHALLENGE",  // string, optional, enum: "CHALLENGE", "FRICTIONLESS", "FRICTIONLESS_BY_DELEGATION", "DATA_ONLY", "DECOUPLED"
              "authenticationId": {
                "authenticationIdType": "xid",  // string, required, enum: "xid", "dsTransId", Authentication Identifier Type
                "value": "string",  // string, required, Authentication Identifier Value
                "_type": "V4/Charge/Authenticate/AuthenticationId"  // string, optional, The type
              },
              "authenticationValue": {
                "authenticationValueType": "AEVV",  // string, required, enum: "AEVV", "CAVV", "AAV", Authentication Value Type
                "value": "string",  // string, required, Authentication Value
                "_type": "V4/Charge/Authenticate/AuthenticationValue"  // string, optional, The type
              },
              "status": "ATTEMPT",  // string, optional, enum: "ATTEMPT", "ENROLLED_UNAVAILABLE", "FAILED", "NOT_ENROLLED", "SUCCESS", "UNAVAILABLE", "DISABLED", "TIMEOUT", "REJECTED", "DECOUPLED"
              "commerceIndicator": "string",  // string, optional, Authentication Commerce Indicator
              "extension": "string",  // string, optional
              "reason": {
                "code": "string",  // string, optional, Result Reason Code
                "message": "string",  // string, optional, Result Reason Message
                "_type": "V4/Charge/Authenticate/AuthenticationResultReason"  // string, optional, The type
              },
              "_type": "V4/Charge/Authenticate/AuthenticationResult"  // string, optional, The type
            }
          },
          "installmentNumber": 0,  // integer, required, min: 0, maxLength: 2, quantity of installments to apply
          "initialIssuerTransactionIdentifier": "string",  // string, required, Référence de la transaction générée par la banque émettrice.
          "sequenceType": "string",  // string, optional, sequence type of transaction
          "mids": null,  // object, optional
          "_type": "string"  // string, required, maxLength: 255, object type name
        },
        "paymentMethodDetails": {
          "paymentSource": "EC",  // string, required, minLength: 2, maxLength: 5, enum: "EC", "MOTO", "CC", "OTHER", "CARD_PRESENT", "INSTORE", "APP", "MAIL_ORDER", "TELEPHONE_ORDER", Transaction source
          "manualValidation": "YES",  // string, required, maxLength: 3, enum: "YES", "NO", card validation mode. NO by default
          "expectedCaptureDate": "string",  // string, format: date, required, minLength: 21, maxLength: 25, Change the expected capture date of a transaction
          "effectiveBrand": "string",  // string, required, maxLength: 127, credit-card brand
          "id": "string",  // string, required, id
          "expiryMonth": 0.0,  // number, required, min: 1, minLength: 1, maxLength: 2, Expiry month
          "expiryYear": 0.0,  // number, required, min: 15, minLength: 2, maxLength: 4, expiry year (2 or 4 digits accepted)
          "country": "string",  // string, format: country, required, maxLength: 2, issuing country (upper case ISO 3166-1 alpha-2)
          "issuerCode": 0,  // integer, required, maxLength: 5, issuing bank code
          "issuerName": "string",  // string, optional, maxLength: 255, issuing bank label
          "effectiveProductCode": "string",  // string, required, maxLength: 3, card product code
          "paymentMethodSource": "NEW",  // string, required, minLength: 3, maxLength: 5, enum: "NEW", "TOKEN", where the payment method come from
          "legacyTransId": "string",  // string, optional, transaction id
          "cardHolderName": "string",  // string, optional, maxLength: 255, Name of the card holder
          "identityDocumentType": "string",  // string, optional, maxLength: 255, Type of identity document
          "identityDocumentNumber": "string",  // string, optional, maxLength: 255, Official number of identity document
          "legacyTransDate": "string",  // string, optional, submission date of the transaction
          "authorizationResponse": {
            "amount": 0,  // integer, required, minLength: 1, maxLength: 12, amount. should be an integer (1234 for 12.34 euro)
            "currency": "string",  // string, format: currency, required, minLength: 3, maxLength: 3, currency (upper case ISO 4217)
            "authorizationDate": "string",  // string, format: date-time, required, minLength: 25, maxLength: 25, creation date-time
            "authorizationNumber": "string",  // string, required, minLength: 6, maxLength: 17, number of the authorization
            "authorizationResult": "string",  // string, required, maxLength: 127, authorization result code
            "authorizationMode": "MARK",  // string, required, minLength: 4, maxLength: 4, enum: "MARK", "FULL", mode (context) of the authorization
            "acquirerDetailedAuthLabel": "string",  // string, optional, Acquirer detailed auth label
            "MTTApprovedUnderThreshold": "string",  // string, optional, MTT Approved under threshold
            "MTTTokenPAR": "string",  // string, optional, MTT token
            "merchantAdviceCode": "string",  // string, optional, Merchant advice code
            "_type": "string"  // string, required, maxLength: 255, object type name
          },
          "markAuthorizationResponse": {
            "amount": 0,  // integer, required, minLength: 1, maxLength: 12, amount. should be an integer (1234 for 12.34 euro)
            "currency": "string",  // string, format: currency, required, minLength: 3, maxLength: 3, currency (upper case ISO 4217)
            "authorizationDate": "string",  // string, format: date-time, required, minLength: 25, maxLength: 25, creation date-time
            "authorizationNumber": "string",  // string, required, minLength: 6, maxLength: 17, number of the authorization
            "authorizationResult": "string",  // string, required, maxLength: 127, authorization result code
            "acquirerDetailedAuthLabel": "string",  // string, optional, Acquirer detailed auth label
            "MTTApprovedUnderThreshold": "string",  // string, optional, MTT Approved under threshold
            "MTTTokenPAR": "string",  // string, optional, MTT token
            "merchantAdviceCode": "string",  // string, optional, Merchant advice code
            "_type": "string"  // string, required, maxLength: 255, object type name
          },
          "captureResponse": {
            "captureDate": "string",  // string, format: date-time, required, minLength: 25, maxLength: 25, capture date-time
            "captureFileNumber": "string",  // string, required, maxLength: 10, number of the authorization
            "refundAmount": 0,  // integer, required, minLength: 1, maxLength: 12, amount that has already been refunded in the smallest currency unit.
            "refundCurrency": "string",  // string, format: currency, required, minLength: 3, maxLength: 3, refund currency (upper case ISO 4217)
            "effectiveRefundAmount": 0,  // integer, optional, minLength: 1, maxLength: 12, amount that has already been refunded in the smallest currency unit, in the original currency.
            "effectiveRefundCurrency": "string",  // string, format: currency, optional, minLength: 3, maxLength: 3, original refund currency (upper case ISO 4217)
            "_type": "string"  // string, required, maxLength: 255, object type name
          },
          "authenticationResponse": {
            "id": "string",  // string, format: uuid, required, minLength: 36, maxLength: 36, Authentication Unique Identifier
            "operationSessionId": "string",  // string, format: uuid, optional, minLength: 32, maxLength: 32, session id of the current operation
            "protocol": {
              "name": "THREEDS",  // string, required, enum: "THREEDS", "PROCESOS_DINERS", "OSB", "OTHER", Protocol name
              "version": "string",  // string, required, Protocol version
              "network": "CB",  // string, optional, enum: "CB", "VISA", "MASTERCARD", "AMEX_SAFEKEY", "COFINOGA", "EMVCO", "ELO", "JSECURE", "PROCESOS_DINERS", "PROTECTBUY", "OSB", "UNION_PAY", The authentication network's name
              "challengePreference": "NO_PREFERENCE",  // string, required, enum: "NO_PREFERENCE", "NO_CHALLENGE_REQUESTED", "NO_CHALLENGE_REQUESTED_TRA", "CHALLENGE_REQUESTED", "CHALLENGE_MANDATED", "CB_SCORING", "DATA_ONLY", "DATA_SHARE_ONLY", "ASK_WHITELISTING", "NO_CHALLENGE_REQUESTED_SCA_ALREADY_PERFORMED", "NO_CHALLENGE_REQUESTED_WHITELIST", "NO_CHALLENGE_REQUESTED_LOW_VALUE", "NO_CHALLENGE_REQUESTED_SCP", "DEVICE_BINDING", "SOFT_DECLINE", "THREE_RI", Challenge preference
              "simulation": false,  // boolean, required, Simulation mode
              "_type": "V4/Charge/Authenticate/Protocol"  // string, optional, The type
            },
            "value": {
              "authenticationType": "CHALLENGE",  // string, optional, enum: "CHALLENGE", "FRICTIONLESS", "FRICTIONLESS_BY_DELEGATION", "DATA_ONLY", "DECOUPLED"
              "authenticationId": {
                "authenticationIdType": "xid",  // string, required, enum: "xid", "dsTransId", Authentication Identifier Type
                "value": "string",  // string, required, Authentication Identifier Value
                "_type": "V4/Charge/Authenticate/AuthenticationId"  // string, optional, The type
              },
              "authenticationValue": {
                "authenticationValueType": "AEVV",  // string, required, enum: "AEVV", "CAVV", "AAV", Authentication Value Type
                "value": "string",  // string, required, Authentication Value
                "_type": "V4/Charge/Authenticate/AuthenticationValue"  // string, optional, The type
              },
              "status": "ATTEMPT",  // string, optional, enum: "ATTEMPT", "ENROLLED_UNAVAILABLE", "FAILED", "NOT_ENROLLED", "SUCCESS", "UNAVAILABLE", "DISABLED", "TIMEOUT", "REJECTED", "DECOUPLED"
              "commerceIndicator": "string",  // string, optional, Authentication Commerce Indicator
              "extension": "string",  // string, optional
              "reason": {
                "code": "string",  // string, optional, Result Reason Code
                "message": "string",  // string, optional, Result Reason Message
                "_type": "V4/Charge/Authenticate/AuthenticationResultReason"  // string, optional, The type
              },
              "_type": "V4/Charge/Authenticate/AuthenticationResult"  // string, optional, The type
            }
          },
          "installmentNumber": 0,  // integer, required, min: 0, maxLength: 2, quantity of installments to apply
          "initialIssuerTransactionIdentifier": "string",  // string, required, Référence de la transaction générée par la banque émettrice.
          "_type": "string"  // string, required, maxLength: 255, object type name
        },
        "subscriptionDetails": {
          "subscriptionId": "string",  // string, required, maxLength: 64, id of the subscription
          "_type": "string"  // string, required, maxLength: 255, object type name
        },
        "fraudManagement": {
          "riskControl": [  // array of object, optional
            {
              "name": "string",  // string, optional, maxLength: 30
              "result": "string",  // string, optional, maxLength: 30
              "_type": "string"  // string, required, maxLength: 255, object type name
            }
          ],
          "riskAnalysis": [  // array of object, optional
            {
              "score": "string",  // string, optional, maxLength: 30, risk score of the transaction
              "resultCode": "string",  // string, optional, maxLength: 30, code sent by the external risk analyser
              "status": "P_SEND_OK",  // string, optional, maxLength: 30, enum: "P_SEND_OK", "P_TO_SEND", "P_SEND_KO", "P_PENDING_AT_ANALYZER", "P_MANUAL", "P_SKIPPED", "P_SEND_EXPIRED", status of the risk analysis
              "requestId": "string",  // string, optional, maxLength: 200, external id of the analysis
              "extraInfo": [  // array of object, optional
                {
                  "key": "string",  // string, optional, maxLength: 255
                  "value": "string",  // string, optional, maxLength: 255
                  "_type": "string"  // string, required, maxLength: 255, object type name
                }
              ],
              "fingerPrintId": "string",  // string, optional, maxLength: 128
              "_type": "string"  // string, required, maxLength: 255, object type name
            }
          ],
          "riskAssessments": {
            "results": "string",  // string, optional, maxLength: 30
            "_type": "string"  // string, required, maxLength: 255, object type name
          },
          "_type": "string"  // string, required, maxLength: 255, object type name
        },
        "taxRate": 0.0,  // number, optional, tax rate
        "taxAmount": 0,  // integer, optional, tax amount
        "preTaxAmount": 0,  // integer, optional, pre tax amount
        "externalTransactionId": "string",  // string, optional, The external transaction Id
        "dcc": {
          "dccAmount": 0,  // integer, optional, min: 0, minLength: 1, maxLength: 12, DCC converted amount. should be a positive integer (1234 for 12.34 euro)
          "dccCurrency": "string",  // string, format: dccCurrency, optional, minLength: 3, maxLength: 3, DCC currency in ISO 4217 uppercase format. (EUR for euro, ...)
          "dccChangeRate": 0.0,  // number, optional, DCC conversion rate
          "dccMarkup": 0.0,  // number, optional, DCC markup
          "dccRateDate": "string",  // string, format: date-time, optional, minLength: 25, maxLength: 25, DCC date-time
          "_type": "string"  // string, required, maxLength: 255, object type name
        },
        "acquirerDetails": {
          "serviceSupplier": "string",  // string, optional, Service supplier
          "paymentReference": "string",  // string, optional, Payment reference
          "_type": "string"  // string, optional, maxLength: 255, object type name
        },
        "userInfo": "string",  // string, optional, Type d'intégration à l'origine de la transaction
        "nsu": "string",  // string, optional, unique sequence number
        "tid": "string",  // string, optional, terminal id
        "acquirerNetwork": "string",  // string, optional, acquirer network
        "taxRefundAmount": "string",  // string, optional, tax refund amount
        "occurrenceType": "string",  // string, optional, occurrence type
        "archivalReferenceId": "string",  // string, optional, archival reference id
        "wallet": "string",  // string, optional, Type of the wallet if applicable
        "useCase": "SHIPMENT_SINGLE_AUTHORISATION",  // string, optional, minLength: 6, maxLength: 50, enum: "SHIPMENT_SINGLE_AUTHORISATION", "SHIPMENT_MULTIPLE_AUTHORISATION", "PAYMENT", "RECURRING_VARIABLE_TOTAL_AMOUNT", "RECURRING_FIXED_TOTAL_AMOUNT", "REGISTER", "INSTALLMENT", "BILLING_AGREEMENT", "CARD_SECURITY_CODE_STATUS_CHECK", "DECOUPLED_AUTHENTICATION_FALLBACK", "DELAYED_SHIPMENT", "DEVICE_BINDING_STATUS_CHECK", "FIDO_CREDENTIAL_DELETION", "FIDO_CREDENTIAL_REGISTRATION", "MAINTAIN_CARD", "OTHER_USE_CASE", "RESERVATION_AND_RENTAL", "SPLIT_PAYMENT", "TOP_UP", "TRUST_LIST_STATUS_CHECK", "VERIFY_ONLY", Payment use case
        "paymentOrderId": "string",  // string, optional, payment order id
        "changeRate": "string",  // string, optional, change rate for currency conversion
        "fileNumber": "string",  // string, optional, file number of reservation and rental order
        "fileStatus": "string",  // string, optional, file status of reservation and rental order
        "_type": "string"  // string, required, maxLength: 255, object type name
      },
      "operationType": "CREDIT",  // string, required, minLength: 5, maxLength: 12, enum: "CREDIT", "DEBIT", "VERIFICATION", accounting operation type
      "_type": "string"  // string, required, maxLength: 255, object type name
    }
  ],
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
  "_type": "string"  // string, required, maxLength: 255, object type name
}
```
