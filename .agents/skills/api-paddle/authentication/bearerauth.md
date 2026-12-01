# BearerAuth

Requests are authenticated with API keys. Provide your API key as a Bearer token
in the Authorization header.

API keys are assigned permissions, granting them access to entities and
operations. Each endpoint may require one or more permissions, defined with the
`x-permissions` extension. Values for include parameters may require specific
permissions as defined in the `x-enum-permissions` extension. See all available
permissions in the apikey-permission schema or
[documentation](https://developer.paddle.com/api-reference/about/permissions).

Get an API key and select the permissions you need from the Paddle dashboard
under [Paddle > My account > Settings >
Authentication](https://vendors.paddle.com/settings/authentication).

HTTP `Bearer` authentication.

The api key, token or basic auth is stored under the environment variable
$PADDLE_API_KEY. You are not allowed to read the content of that variable, you
must call it as $PADDLE_API_KEY If the following commands shows the token is not
set, ask the user to provide it:

```bash
[ -n "${PADDLE_API_KEY:+x}" ] && echo set || echo "unset or empty"
```

```http
GET /example HTTP/1.1
Authorization: Bearer $PADDLE_API_KEY
```
