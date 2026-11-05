# React rules

These rules add to [`typescript.md`](typescript.md) for the React code in this
project.

## Props

- Always name a React component's props just `Props`. Do not name props after
  the component, such as `MyComponentProps`.
- A React component's props are always their own `type Props`, even when there
  is only one property. This is the exception to the TypeScript rule against
  creating a type that is never reused.

## React Code Style

- **One component per file.**
- Split up components into logical sub-components. Avoid monolithic components.
- Use our internal UI library (if one exists) or Mantine components.
- Do not build new core UI elements from scratch unless specifically asked to.
- Define functional components with the function keyword instead of arrow
  functions. Example:

  ```ts
  // Bad:
  const MyComponent = () => {};

  // Good:
  function MyComponent() {}
  ```

- Use ternaries for conditional rendering instead of short-circuited
  evaluations. For example:

  ```ts
  // Bad:
  <div>{someCondition && <MyComponent />}</div>

  // Good:
  <div>{someCondition ? <MyComponent /> : null}</div>
  ```

## Data Fetching

- Use TanStack Query (`@tanstack/react-query`). If the project
  provides `useQuery` and `useMutation` wrappers, use those instead of
  importing from `@tanstack/react-query` directly.

## Icons

- Use `@tabler/icons-react`

## Library-specific usage

### React-query

- If the project provides `useQuery` and `useMutation` wrappers, use those
  instead of importing from `@tanstack/react-query` directly.
- When using `useMutation` (or any hooks that wrap it), call the non-async mutate
  function and set necessary `onSuccess` and `onError` handlers at the hook level.
  Do not call `mutateFunc.async()` unless strictly necessary, which is rare.

### Mantine

- Before using any Mantine component, check if the project has a wrapper (for
  example under `src/lib/ui`) that you can use instead.
- If the project provides a `useForm` wrapper, use it instead of Mantine's
  `useForm` directly.
- When using `useForm`, always set a `key={form.key('fieldId')}` prop
  to each input component even if they are not in an array.
