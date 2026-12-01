# reporting_transactions.auction_info

The auction information.

```jsonc
{
  "auction_site": "string",  // string, optional, minLength: 1, maxLength: 200, pattern: "^[a-zA-Z0-9_'\-., ":;\!?]*$", The name of the auction site.
  "auction_item_site": "string",  // string, optional, minLength: 1, maxLength: 4000, pattern: "^[a-zA-Z0-9_'\-., ":;\!?]*$", The auction site URL.
  "auction_buyer_id": "string",  // string, optional, minLength: 1, maxLength: 500, pattern: "^[a-zA-Z0-9_'\-., ":;\!?]*$", The ID of the buyer who makes the purchase in the auction. This ID might be different from the payer ID provided for the payment.
  "auction_closing_date": "string"  // string, format: ppaas_date_time_v3, optional, minLength: 20, maxLength: 64, pattern: "^[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[1-2][0-9]|3[0-1])[T,t]([0-1][0-9]|2[0-3]):[0-5][0-9]:([0-5][0-9]|60)([.][0-9]+)?([Zz]|[+-][0-9]{2}:[0-9]{2})$", The date and time, in [Internet date and time format](https://tools.ietf.org/html/rfc3339#section-5.6). Seconds are required while fractional seconds are optional.<blockquote><strong>Note:</strong> The regular expression provides guidance but does not reject all invalid dates.</blockquote>
}
```
