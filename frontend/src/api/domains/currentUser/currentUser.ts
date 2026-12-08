import { apiCall, sdk } from '@/api/client'
import { isApiError } from '@/api/errors'

import { fromUserProfile, toPatchMeRequest } from './converters'
import type { CurrentUser, ProfileUpdate } from './types'

/**
 * The signed-in user, or `null` when nobody is signed in.
 *
 * A 401 here is an answer, not a failure: it is how the backend says the
 * session is gone, and every caller renders the signed-out interface for it.
 */
export async function fetchCurrentUser(): Promise<CurrentUser | null> {
    try {
        return fromUserProfile(await apiCall(() => sdk.me()))
    } catch (error) {
        if (isApiError(error) && error.status === 401) {
            return null
        }
        throw error
    }
}

export async function updateCurrentUser(
    profile: ProfileUpdate,
): Promise<CurrentUser> {
    return fromUserProfile(
        await apiCall(() => sdk.updateMe({ body: toPatchMeRequest(profile) })),
    )
}
