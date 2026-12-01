# MethodDetails

Information about the payment method used for a payment attempt.

```jsonc
{
  "type": "alipay",  // string, required, enum: "alipay", "apple_pay", "bancontact", "blik", "card", "google_pay", "ideal", "kakao_pay", "korea_local", "south_korea_local_card", "mb_way", "naver_pay", "offline", "payco", "paypal", "pix", "samsung_pay", "unknown", "upi", "wechat_pay", "wire_transfer", Type of payment method used for this payment attempt.
  "underlying_details": null,  // any, required
  "south_korea_local_card": null,  // any, required, Information about the Korean credit or debit card used to pay. `null` unless `type` is `south_korea_local_card`.
  "card": null,  // any, required, Information about the credit or debit card used to pay. `null` unless `type` is `card`.
  "paypal": null  // any, required, Information about the PayPal account used to pay. `null` unless `type` is `paypal`.
}
```
