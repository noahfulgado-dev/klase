import { Head, Link, useForm } from '@inertiajs/react';
import { ArrowRight } from 'lucide-react';
import type { FormEvent } from 'react';

import { AuthLayout } from '../../components/auth/AuthLayout';
import { TextField } from '../../components/auth/TextField';

export default function Login() {
    const { data, setData, post, processing, errors, reset } = useForm({
        email: '',
        password: '',
        remember: false,
    });

    function submit(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        post('/login', {
            onFinish: () => reset('password'),
        });
    }

    function fillDemoAccount() {
        setData({
            email: 'demo@klase.test',
            password: 'password',
            remember: true,
        });
    }

    return (
        <>
            <Head title="Sign in - Klase" />

            <AuthLayout
                title="Welcome back."
                description="Sign in to open your gradebook, class records, and report cards."
                footer={
                    <>
                        New to Klase?{' '}
                        <Link href="/register" className="font-medium text-accent underline-offset-4 hover:underline">
                            Create an account
                        </Link>
                    </>
                }
            >
                <form onSubmit={submit} noValidate className="space-y-5">
                    <TextField
                        label="Email address"
                        name="email"
                        type="email"
                        autoComplete="email"
                        autoFocus
                        required
                        placeholder="you@school.edu.ph"
                        value={data.email}
                        onChange={(event) => setData('email', event.target.value)}
                        error={errors.email}
                    />
                    <TextField
                        label="Password"
                        name="password"
                        type="password"
                        autoComplete="current-password"
                        required
                        placeholder="Enter your password"
                        value={data.password}
                        onChange={(event) => setData('password', event.target.value)}
                        error={errors.password}
                    />

                    <label className="flex w-fit cursor-pointer items-center gap-2.5 text-[13px] text-ink-soft">
                        <input
                            type="checkbox"
                            name="remember"
                            checked={data.remember}
                            onChange={(event) => setData('remember', event.target.checked)}
                            className="size-4 rounded-[4px] border-line-strong accent-accent"
                        />
                        Keep me signed in on this device
                    </label>

                    <button
                        type="submit"
                        disabled={processing}
                        className="inline-flex h-11 w-full items-center justify-center gap-2 rounded-[6px] bg-accent px-5 text-[14px] font-medium text-white transition-colors duration-150 hover:bg-[#3d5f4c] focus-visible:outline-accent disabled:cursor-not-allowed disabled:opacity-70"
                    >
                        {processing ? 'Signing in…' : 'Sign in'}
                        {!processing ? <ArrowRight className="size-4" strokeWidth={1.75} /> : null}
                    </button>
                </form>

                <div className="mt-6 rounded-[8px] border border-line bg-[#FBFBF8] p-4">
                    <div className="flex flex-wrap items-center justify-between gap-3">
                        <div>
                            <p className="font-mono text-[9.5px] uppercase tracking-[0.14em] text-muted">
                                Demo account
                            </p>
                            <p className="mt-1.5 font-mono text-[11.5px] text-ink-soft">demo@klase.test · password</p>
                        </div>
                        <button
                            type="button"
                            onClick={fillDemoAccount}
                            className="inline-flex h-8 items-center rounded-[5px] border border-line-strong bg-white px-3 text-[12px] font-medium text-ink transition-colors duration-150 hover:border-[#c4cabd] hover:bg-[#fcfcfa]"
                        >
                            Use demo account
                        </button>
                    </div>
                </div>
            </AuthLayout>
        </>
    );
}
