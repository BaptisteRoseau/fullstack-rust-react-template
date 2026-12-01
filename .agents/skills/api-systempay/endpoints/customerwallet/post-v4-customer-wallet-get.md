# POST /V4/CustomerWallet/Get

| | |
| --- | --- |
| **Method** | `POST` |
| **URL** | `/V4/CustomerWallet/Get` |
| **Full URL** | `https://api.systempay.fr/api-payment/V4/CustomerWallet/Get` |
| **Auth** | basicAuth |
| **Request Content-Type** | `application/json` |

## Input

### Payload

```jsonc
{
  "customerReference": "string",  // string, required, maxLength: 63, customer merchant reference  (identified by the merchant)
  "tokenStatus": "ALL"  // string, optional, minLength: 3, maxLength: 9, enum: "ALL", "ACTIVE", "EXPIRED", "CANCELLED", customer wallet's tokens status to search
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
    "customerReference": "string",  // string, optional, maxLength: 63, The customer wallet reference  (identified by the merchant)
    "tokens": [  // array of object, optional
      {
        "status": "ACTIVE",  // string, optional, maxLength: 63, enum: "ACTIVE", "EXPIRED", "CANCELLED", token status
        "paymentMethodType": "CARD",  // string, required, maxLength: 64, enum: "CARD", "SDD", payment method type. card by default
        "paymentMethodToken": "string",  // string, required, minLength: 1, maxLength: 50, payment method token
        "metadata": null,  // object, optional, maxLength: 16000, key/value custom metadata defined by the merchant
        "creationDate": "string",  // string, format: date-time, required, minLength: 25, maxLength: 25, creation date-time
        "cancellationDate": "string",  // string, format: date-time, required, minLength: 25, maxLength: 25, cancellation date-time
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
        "tokenDetails": {
          "effectiveBrand": "string",  // string, required, maxLength: 127, credit-card brand
          "pan": "string",  // string, required, minLength: 10, maxLength: 19, obfuscated pan
          "expiryMonth": 0.0,  // number, required, min: 1, minLength: 1, maxLength: 2, Expiry month
          "expiryYear": 0.0,  // number, required, min: 15, minLength: 2, maxLength: 4, expiry year (2 or 4 digits accepted)
          "country": "string",  // string, format: country, required, maxLength: 2, issuing country (upper case ISO 3166-1 alpha-2)
          "issuerCode": 0,  // integer, required, maxLength: 5, issuing bank code
          "issuerName": "string",  // string, optional, maxLength: 255, issuing bank label
          "effectiveProductCode": "string",  // string, required, maxLength: 3, card product code
          "paymentSource": "EC",  // string, required, minLength: 2, maxLength: 5, enum: "EC", "MOTO", "CC", "OTHER", "CARD_PRESENT", "INSTORE", "APP", "MAIL_ORDER", "TELEPHONE_ORDER", Transaction source
          "mid": "string",  // string, required, maxLength: 128, merchant identification number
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
          "authenticationResponse": "string",  // string, optional
          "initialIssuerTransactionIdentifier": "string",  // string, optional, Référence de la transaction générée par la banque émettrice.
          "wallet": "string",  // string, optional, Type of the wallet if applicable
          "_type": "string"  // string, required, maxLength: 255, object type name
        },
        "networkTokenDetails": {
          "networkTokenReference": "string",  // string, optional, The network token reference
          "networkTokenStatus": "string",  // string, optional, The network token status
          "networkTokenData": {
            "expiryMonth": 0.0,  // number, optional, min: 1, minLength: 1, maxLength: 2, Expiry month
            "expiryYear": 0.0,  // number, optional, min: 15, minLength: 2, maxLength: 4, expiry year (2 or 4 digits accepted)
            "lastFour": "string"  // string, optional, Last four card digits
          }
        },
        "_type": "string"  // string, required, maxLength: 255, object type name
      }
    ],
    "_type": "string"  // string, required, maxLength: 255, object type name
  }
}
```
