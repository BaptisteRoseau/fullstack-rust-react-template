# TokenMandate

```jsonc
{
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
}
```
