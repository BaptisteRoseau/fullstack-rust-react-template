import { apiCall } from '@/api/client'
import { logout as logoutRequest } from '@/api/generated'

export { loginUrl, registerUrl } from '@/api/client'

export async function logout(): Promise<void> {
    await apiCall(() => logoutRequest())
}
