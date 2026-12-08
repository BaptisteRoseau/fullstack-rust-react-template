import { apiCall, sdk } from '@/api/client'

import { fromGetUserResponse } from './converters'
import type { User } from './types'

export async function fetchUser(userId: string): Promise<User> {
    return fromGetUserResponse(
        await apiCall(() => sdk.getUser({ path: { uuid: userId } })),
    )
}
