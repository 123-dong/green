import Router from "preact-router";
import { Home } from "./pages/Home";
import { AuthGuard } from "./pages/Login";

export function App() {
  return (
    <Router>
      <div path="/">
        <AuthGuard>
          <Home path="/" />
        </AuthGuard>
      </div>
    </Router>
  );
}
