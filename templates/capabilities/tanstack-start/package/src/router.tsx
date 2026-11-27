import { createRouter } from "@tanstack/react-router";
import { routeTree } from "@/routeTree.gen";

/**
 * Builds the router instance. Kept private so `AppRouter` can be derived from
 * its inferred type while `getRouter` still declares an explicit return type.
 */
function _createAppRouter() {
  return createRouter({
    routeTree,
    scrollRestoration: true,
  });
}

/** The application's router, with the full type of its route tree. */
export type AppRouter = ReturnType<typeof _createAppRouter>;

/**
 * Creates the application router. TanStack Start calls `getRouter` to build a
 * fresh router instance for every request (server) and once on the client. The
 * route tree is generated automatically by Start from the files in
 * `src/routes`. Do not edit `routeTree.gen.ts` by hand.
 */
export function getRouter(): AppRouter {
  return _createAppRouter();
}

// Register the router instance for full type safety across the app.
declare module "@tanstack/react-router" {
  interface Register {
    router: AppRouter;
  }
}
