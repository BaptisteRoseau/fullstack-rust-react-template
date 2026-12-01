---
name: api-paddle
description: The API documentation and specifications of Paddle API
allowed-tools:
  - Read
  - Bash(ls *)
  - Bash(grep *)
  - Bash(find *)
---

# Paddle API Documentation

**Version:** 1.0 | **License:** [Paddle Market
Ltd.](https://www.paddle.com/legal/terms) | **Terms of Service:**
<https://www.paddle.com/legal/terms>

**Source:** the official Paddle OpenAPI specification,
<https://github.com/PaddleHQ/paddle-openapi>, trimmed to the endpoints a payment backend uses.

**Servers:**

- <https://sandbox-api.paddle.com> — Sandbox
- <https://api.paddle.com> — Live

**External Docs:** [Paddle Developer Center](https://developer.paddle.com/)

## API Description

Paddle Billing is a complete subscription and recurring revenue management
platform, designed for modern SaaS businesses. It helps you increase your
revenue, retain customers, and scale your operations.

The Paddle API lets you create, read, and update information in your Paddle
Billing system. You can use it to integrate Paddle with your app or third-party
solutions.

See <https://developer.paddle.com/> to learn more.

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
