# TransactionPaymentAttempt

```jsonc
{
  "payment_attempt_id": "string",  // string, required, UUID for this payment attempt.
  "stored_payment_method_id": "string",  // string, required, UUID for the stored payment method used for this payment attempt. Deprecated - use `payment_method_id` instead.
  "payment_method_id": null,  // any, required, Paddle ID of the payment method used for this payment attempt, prefixed with `paymtd_`.
  "amount": "string",  // string, required, Amount for collection in the lowest denomination of a currency (e.g. cents for USD).
  "status": "authorized",  // string, required, enum: "authorized", "authorized_flagged", "canceled", "captured", "error", "action_required", "pending_no_action_required", "created", "unknown", "dropped", Status of this payment attempt.
  "error_code": null,  // any, required, Reason why a payment attempt failed. Returns `null` if payment captured successfully.
  "method_details": {
    "type": "alipay",  // string, required, enum: "alipay", "apple_pay", "bancontact", "blik", "card", "google_pay", "ideal", "kakao_pay", "korea_local", "south_korea_local_card", "mb_way", "naver_pay", "offline", "payco", "paypal", "pix", "samsung_pay", "unknown", "upi", "wechat_pay", "wire_transfer", Type of payment method used for this payment attempt.
    "underlying_details": null,  // any, required
    "south_korea_local_card": null,  // any, required, Information about the Korean credit or debit card used to pay. `null` unless `type` is `south_korea_local_card`.
    "card": null,  // any, required, Information about the credit or debit card used to pay. `null` unless `type` is `card`.
    "paypal": null  // any, required, Information about the PayPal account used to pay. `null` unless `type` is `paypal`.
  },
  "created_at": "string",  // string, format: date-time, required, RFC 3339 datetime string of when this entity was created. Set automatically by Paddle.
  "captured_at": null  // any, required, RFC 3339 datetime string of when this payment was captured. `null` if `status` is not `captured`.
}
```
