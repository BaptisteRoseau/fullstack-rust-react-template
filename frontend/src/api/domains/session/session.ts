import { apiCall, sdk } from '@/api/client'

export { loginUrl, registerUrl } from '@/api/client'

export async function logout(): Promise<void> {
    await apiCall(() => sdk.logout())
}
