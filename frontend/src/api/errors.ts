import { useLingui } from '@lingui/react/macro'
import { useCallback, useMemo } from 'react'

/**
 * The failure causes the backend reports. `client.ts` checks this list against
 * the generated `ApiErrorId`, so a cause the backend drops stops compiling.
 */
export const API_ERROR_IDS = [
    'UNEXPECTED',
    'UNAUTHORIZED',
    'FORBIDDEN',
    'TOKEN_EXPIRED',
    'NOT_FOUND',
    'TOO_MANY_REQUESTS',
    'HEADER_INVALID_ASCII_CHARACTERS',
] as const

export type ServerApiErrorId = (typeof API_ERROR_IDS)[number]

/**
 * Failure causes the backend cannot report, because the request never produced
 * a documented response: `NETWORK` when `fetch` itself rejected, `PARSE` when
 * the body did not match the backend's error body.
 */
export const LOCAL_API_ERROR_IDS = ['NETWORK', 'PARSE'] as const

export type LocalApiErrorId = (typeof LOCAL_API_ERROR_IDS)[number]

export type AnyApiErrorId = ServerApiErrorId | LocalApiErrorId

/** Every failure the API layer raises, whatever its cause. */
export class ApiError extends Error {
    constructor(
        message: string,
        readonly status: number,
        readonly id: AnyApiErrorId,
        readonly body: unknown,
    ) {
        super(message)
        this.name = 'ApiError'
    }
}

export function isApiError(error: unknown): error is ApiError {
    return error instanceof ApiError
}

/** Builds an [`ApiError`] from a `fetch` rejection: offline, DNS, CORS. */
export function toNetworkError(cause: unknown): ApiError {
    const message =
        cause instanceof Error ? cause.message : 'The request could not be sent'
    return new ApiError(message, 0, 'NETWORK', cause)
}

type ApiErrorHandlers<T> = Partial<
    Record<AnyApiErrorId, (error: ApiError) => T>
> & {
    default: (error: unknown) => T
}

/**
 * Branches on why a call failed rather than on its status code, so a call site
 * never has to know that "expired session" and "not signed in" share a 401.
 */
export function matchApiError<T>(
    error: unknown,
    handlers: ApiErrorHandlers<T>,
): T {
    if (isApiError(error)) {
        const handler = handlers[error.id]
        if (handler) {
            return handler(error)
        }
    }
    return handlers.default(error)
}

/**
 * Turns a failure into a message meant for the user, in their language.
 *
 * `fallback` covers errors that never reached the API layer; the backend's own
 * English `error` string is for logs, never for the interface.
 */
export function useApiErrorMessage() {
    const { t } = useLingui()

    const messages = useMemo<Record<AnyApiErrorId, string>>(
        () => ({
            UNEXPECTED: t`Something went wrong. Please try again.`,
            UNAUTHORIZED: t`You need to be signed in to do that.`,
            FORBIDDEN: t`You are not allowed to do that.`,
            TOKEN_EXPIRED: t`Your session has expired. Please sign in again.`,
            NOT_FOUND: t`This resource no longer exists.`,
            TOO_MANY_REQUESTS: t`Too many requests. Please wait a moment and try again.`,
            HEADER_INVALID_ASCII_CHARACTERS: t`The request contained characters the server cannot read.`,
            NETWORK: t`The server could not be reached. Check your connection.`,
            PARSE: t`The server sent a response the application cannot read.`,
        }),
        [t],
    )

    return useCallback(
        (error: unknown, fallback?: string): string =>
            isApiError(error)
                ? messages[error.id]
                : (fallback ?? messages.UNEXPECTED),
        [messages],
    )
}
