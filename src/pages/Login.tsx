import { useEffect, useState } from "preact/hooks";

type User = {
  name: string;
  email: string;
};

function AuthBox({ user }: { user: User | null }) {
  const login = () => {
    window.location.href = "/api/login";
  };

  const logout = async () => {
    await fetch("/api/logout", {
      method: "POST",
      credentials: "include",
    });
    window.location.reload();
  };

  if (!user) {
    return (
      <button onClick={login} class="btn btn-primary">
        Login
      </button>
    );
  }

  return (
    <div class="flex items-center gap-2">
      <div>
        <div>{user.name}</div>
        <div>{user.email}</div>
      </div>
      <button onClick={logout} class="btn btn-secondary">
        Logout
      </button>
    </div>
  );
}

export function AuthGuard({ children }: { children: any }) {
  const [user, setUser] = useState<User | null | undefined>(undefined);

  useEffect(() => {
    fetch("/api/me", { credentials: "include" })
      .then((r) => (r.ok ? r.json() : null))
      .then(setUser)
      .catch(() => setUser(null));
  }, []);

  if (user === undefined)
    return (
      <div>
        <span class="loading loading-spinner loading-xl"></span>
      </div>
    );

  return (
    <>
      <AuthBox user={user} />
      {user && children}
    </>
  );
}
