import Router from "preact-router";
import { Home } from "./pages/Home";
import { AuthGuard } from "./pages/Login";

// export function App() {
//   return (
//     <Router>
//       <div path="/">
//         <AuthGuard>
//           <Home />
//         </AuthGuard>
//       </div>
//     </Router>
//   );
// }
export function App() {
  return (
    <Router>
      <div path="/">
        <Home />
      </div>
    </Router>
  );
}
