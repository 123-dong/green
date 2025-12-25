// import { h } from "preact";
import { useEffect, useState } from "preact/hooks";
import { route } from "preact-router";
import { JSX } from "preact";

export type User = { nickname: string; avatar: string };

export function AuthBox({ user }: { user: User | null }) {
  if (!user)
    return (
      <button
        onClick={() => (window.location.href = "/api/login")}
        class="btn btn-primary"
      >
        Login
      </button>
    );

  return (
    <div class="flex items-center gap-2">
      <div>
        <div>{user.nickname}</div>
        <div>{user.avatar}</div>
      </div>
      <button
        onClick={async () => {
          await fetch("/api/logout", {
            method: "POST",
            credentials: "include",
          });
          window.location.reload();
        }}
        class="btn btn-secondary"
      >
        Logout
      </button>
    </div>
  );
}

export function AuthGuard({ children }: { children: JSX.Element }) {
  const [user, setUser] = useState<User | null | undefined>();

  useEffect(() => {
    fetch("/api/me", { credentials: "include" })
      .then((r) => (r.ok ? r.json() : null))
      .then(setUser)
      .catch(() => setUser(null));
  }, []);

  useEffect(() => {
    if (user === null) route("/login");
  }, [user]);

  if (user === undefined)
    return (
      <div>
        <span class="loading loading-spinner loading-xl"></span>
      </div>
    );

  return (
    user && (
      <>
        <AuthBox user={user} />
        {children}
      </>
    )
  );
}

export function Login() {
  return (
    <div class="flex flex-col items-center justify-center h-screen">
      <h1>Welcome!</h1>
      <button
        onClick={() => (window.location.href = "/api/login")}
        class="btn btn-primary mt-4"
      >
        Login
      </button>
    </div>
  );
}
