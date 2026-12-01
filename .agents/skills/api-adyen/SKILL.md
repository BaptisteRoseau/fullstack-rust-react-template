---
name: api-adyen
description: The API documentation and specifications of Adyen Checkout API
allowed-tools:
  - Read
  - Bash(ls *)
  - Bash(grep *)
  - Bash(find *)
---

# Adyen Checkout API Documentation

**Version:** 72 | **Terms of Service:**
<https://www.adyen.com/legal/terms-and-conditions>

**Source:** the official Adyen OpenAPI specification,
<https://github.com/Adyen/adyen-openapi> (CheckoutService v72), trimmed to the endpoints a payment backend uses.

**Servers:**

- <https://checkout-test.adyen.com/v72>

## API Description

Adyen Checkout API provides a simple and flexible way to initiate and authorise
online payments. You can use the same integration for payments made with cards
(including 3D Secure), mobile wallets, and local payment methods (for example,
iDEAL and Sofort).

This API reference provides information on available endpoints and how to
interact with them. To learn more about the API, visit [online payments
documentation](https://docs.adyen.com/online-payments).

## Authentication

Each request to Checkout API must be signed with an API key. For this, [get your
API
key](https://docs.adyen.com/development-resources/api-credentials#generate-api-key)
from your Customer Area, and set this key to the `X-API-Key` header value, for
example:

```text
curl
-H "Content-Type: application/json" \
-H "X-API-Key: YOUR_API_KEY" \
...
```

## Versioning

Checkout API supports
[versioning](https://docs.adyen.com/development-resources/versioning) using a
version suffix in the endpoint URL. This suffix has the following format: "vXX",
where XX is the version number.

For example:

```text
https://checkout-test.adyen.com/v72/payments
```

## Server-side API libraries

We provide open-source [server-side API
libraries](https://docs.adyen.com/development-resources/libraries/) in several
languages:

- PHP
- Java
- Node.js
- .NET
- Go
- Python
- Ruby
- Apex (beta)

See our [integration
examples](https://github.com/adyen-examples#%EF%B8%8F-official-integration-examples)
for example uses of the libraries.

## Developer resources

Checkout API is available through a Postman collection. Click the button below
to create a fork, then set the environment variables at
**Environments**&nbsp;>&nbsp;**Adyen&nbsp;APIs**.

[![Run in
Postman](https://run.pstmn.io/button.svg)](https://god.gw.postman.com/run-collection/25716737-46ad970e-dc9e-4246-bac2-769c6083e7b5?action=collection%2Ffork&source=rip_markdown&collection-url=entityId%3D25716737-46ad970e-dc9e-4246-bac2-769c6083e7b5%26entityType%3Dcollection%26workspaceId%3Da8d63f9f-cfc7-4810-90c5-9e0c60030d3e#?env%5BAdyen%20APIs%5D=W3sia2V5IjoiWC1BUEktS2V5IiwidmFsdWUiOiIiLCJlbmFibGVkIjp0cnVlLCJ0eXBlIjoic2VjcmV0In0seyJrZXkiOiJZT1VSX01FUkNIQU5UX0FDQ09VTlQiLCJ2YWx1ZSI6IiIsImVuYWJsZWQiOnRydWUsInR5cGUiOiJkZWZhdWx0In0seyJrZXkiOiJZT1VSX0NPTVBBTllfQUNDT1VOVCIsInZhbHVlIjoiIiwiZW5hYmxlZCI6dHJ1ZSwidHlwZSI6ImRlZmF1bHQifSx7ImtleSI6IllPVVJfQkFMQU5DRV9QTEFURk9STSIsInZhbHVlIjoiIiwiZW5hYmxlZCI6dHJ1ZSwidHlwZSI6ImRlZmF1bHQifV0=)

## Going live

To access the live endpoints, you need an API key from your live Customer Area.

The live endpoint URLs contain a prefix which is unique to your company account,
for example:

```text
https://{PREFIX}-checkout-live.adyenpayments.com/checkout/v72/payments
```

Get your `{PREFIX}` from your live Customer Area under **Developers** > **API
URLs** > **Prefix**.

When preparing to do live transactions with Checkout API, follow the [go-live
checklist](https://docs.adyen.com/online-payments/go-live-checklist) to make
sure you've got all the required configuration in place.

## Release notes

Have a look at the [release
notes](https://docs.adyen.com/online-payments/release-notes?integration_type=api&version=72)
to find out what changed in this version!

## Navigation

Given your goal, read the relevant index.md file links bellow and subsequent
file to the endpoints required to achieve your task. Avoid using `ls` and
`grep`, use them only when after the indexes if they did not provide the
information required, or if you have to search for a specific pattern. Only
follow markdown links references required to achieve your goal. The less files
you read, the better.

Read the following files depending on your current needs:

- [authentication/index.md](./authentication/index.md): Authentication workflows
- [endpoints/index.md](./endpoints/index.md): API endpoints
- [schemas/index.md](./schemas/index.md): Data schemas, only if you need them
  alone. They are already included in endpoints.

## OpenAPI Manifest

The raw OpenAPI manifest is available at [`openapi.json`](./openapi.json). It is
provided only for tools that require the raw spec — e.g. generating an SDK, a
Swagger/OpenAPI client, or a fuzzer. Do **not** read it to navigate this API:
the indexed markdown files above contain the same information organized for far
fewer tokens.
