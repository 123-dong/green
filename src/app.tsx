import { h } from "preact";
import Router from "preact-router";
import { Login, AuthGuard } from "./pages/Login";
import { Home } from "./pages/Home";

// --- App ---
export function App() {
  return (
    <Router>
      <Login path="/login" />
      <AuthGuard path="/">
        <Home />
      </AuthGuard>
    </Router>
  );
}
