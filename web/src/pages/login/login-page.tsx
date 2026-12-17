import { useQuery } from '@tanstack/react-query'
import { Link, useSearch } from '@tanstack/react-router'
import { AuthLayout } from '@/widgets/auth-layout/auth-layout'
import { SignInForm } from '@/features/auth/sign-in-form'
import { legalDocumentsQuery } from '@/entities/session/legal-queries'
import {
  Card,
  CardContent,
  CardDescription,
  CardHeader,
} from '@/shared/ui/card'

export const LoginPage = () => {
  const { redirect } = useSearch({ from: '/login' })
  const { data: legal } = useQuery(legalDocumentsQuery)
  // D68: with open sign-up off, accounts arrive by invitation only.
  const signUpOpen = legal?.registration_open !== false
  return (
    <AuthLayout>
      <Card>
        <CardHeader>
          <h1 className='text-lg leading-none font-semibold'>Sign in</h1>
          <CardDescription>
            {signUpOpen ? (
              <>
                New to Sathyavathi?{' '}
                <Link
                  to='/register'
                  search={{ redirect }}
                  className='text-primary underline'
                >
                  Create an account
                </Link>
              </>
            ) : (
              'Accounts are created by invitation.'
            )}
          </CardDescription>
        </CardHeader>
        <CardContent>
          <SignInForm redirectTo={redirect} />
        </CardContent>
      </Card>
    </AuthLayout>
  )
}
