import { Form, Link } from '@inertiajs/react';

import { FormField } from '@/components/form-field';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Field, FieldGroup, FieldLabel } from '@/components/ui/field';
import AuthLayout from '@/layouts/auth-layout';

export default function Login() {
    return (
        <AuthLayout
            title="Welcome back"
            description="Log in to your workspace"
            footer={
                <>
                    No account yet?{' '}
                    <Link href="/register" className="font-medium text-foreground underline underline-offset-4">
                        Create one
                    </Link>
                </>
            }
        >
            <Form action="/login" method="post" resetOnError={['password']}>
                {({ errors, processing }) => (
                    <FieldGroup>
                        <FormField
                            label="Email"
                            name="email"
                            type="email"
                            autoComplete="email"
                            autoFocus
                            required
                            error={errors.email}
                        />
                        <FormField
                            label="Password"
                            name="password"
                            type="password"
                            autoComplete="current-password"
                            required
                            error={errors.password}
                        />
                        <Field orientation="horizontal">
                            <Checkbox id="remember" name="remember" value="true" />
                            <FieldLabel htmlFor="remember" className="font-normal">
                                Remember me
                            </FieldLabel>
                        </Field>
                        <Button type="submit" disabled={processing} className="w-full">
                            Log in
                        </Button>
                    </FieldGroup>
                )}
            </Form>
        </AuthLayout>
    );
}
