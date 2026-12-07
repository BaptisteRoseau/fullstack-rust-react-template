import {
    randEmail,
    randFirstName,
    randLastName,
    randUserName,
    randUuid,
} from '@ngneat/falso'

import type { CurrentUser } from '@/api/domains/currentUser'
import type { GetMeResponse } from '@/api/generated'

export function buildCurrentUser(
    overrides: Partial<CurrentUser> = {},
): CurrentUser {
    return {
        id: randUuid(),
        username: randUserName(),
        email: randEmail(),
        firstName: randFirstName(),
        lastName: randLastName(),
        permissions: [],
        createdAt: new Date(),
        updatedAt: new Date(),
        ...overrides,
    }
}

/**
 * The wire shape, which is not the domain shape: `createdAt` and `updatedAt`
 * are Unix timestamps in milliseconds here and `Date`s in {@link buildCurrentUser}.
 */
export function buildGetMeResponse(
    overrides: Partial<GetMeResponse> = {},
): GetMeResponse {
    return {
        id: randUuid(),
        username: randUserName(),
        email: randEmail(),
        firstName: randFirstName(),
        lastName: randLastName(),
        permissions: [],
        createdAt: Date.now(),
        updatedAt: Date.now(),
        ...overrides,
    }
}
